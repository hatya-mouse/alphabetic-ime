#include "ime_service.h"

#include <algorithm>
#include <cwctype>
#include <new>
#include <string>

namespace {
HRESULT SetCompositionText(TfEditCookie cookie, ITfContext *context,
                           ITfComposition *composition,
                           const std::wstring &text) {
    ITfRange *range = nullptr;
    HRESULT hr = composition->GetRange(&range);
    if (SUCCEEDED(hr)) {
        hr = range->SetText(cookie, 0, text.c_str(),
                            static_cast<LONG>(text.size()));
    }
    if (SUCCEEDED(hr))
        hr = range->Collapse(cookie, TF_ANCHOR_END);
    if (SUCCEEDED(hr)) {
        TF_SELECTION selection{};
        selection.range = range;
        selection.style.ase = TF_AE_NONE;
        selection.style.fInterimChar = FALSE;
        hr = context->SetSelection(cookie, 1, &selection);
    }
    if (range)
        range->Release();
    return hr;
}

class EditSession final : public ITfEditSession {
public:
    EditSession(InputProcessor *owner, ITfContext *context, EditAction action,
                std::wstring text)
        : references_(1), owner_(owner), context_(context), action_(action),
          text_(std::move(text)) {
        owner_->AddRef();
        context_->AddRef();
    }

    ~EditSession() {
        context_->Release();
        owner_->Release();
    }

    HRESULT QueryInterface(REFIID iid, void **object) override {
        if (!object)
            return E_POINTER;
        *object = nullptr;
        if (iid == IID_IUnknown || iid == __uuidof(ITfEditSession)) {
            *object = static_cast<ITfEditSession *>(this);
            AddRef();
            return S_OK;
        }
        return E_NOINTERFACE;
    }

    ULONG AddRef() override { return InterlockedIncrement(&references_); }
    ULONG Release() override {
        const ULONG count = InterlockedDecrement(&references_);
        if (count == 0)
            delete this;
        return count;
    }

    HRESULT DoEditSession(TfEditCookie cookie) override {
        return owner_->Apply(cookie, context_, action_, text_);
    }

private:
    volatile LONG references_;
    InputProcessor *owner_;
    ITfContext *context_;
    EditAction action_;
    std::wstring text_;
};

} // namespace

InputProcessor::InputProcessor()
    : references_(1), clientId_(TF_CLIENTID_NULL), manager_(nullptr),
      composition_(nullptr) {
    InterlockedIncrement(&g_objectCount);
}

InputProcessor::~InputProcessor() {
    if (composition_)
        composition_->Release();
    if (manager_)
        manager_->Release();
    DestroyRustSuggester(&suggester_);
    InterlockedDecrement(&g_objectCount);
}

HRESULT InputProcessor::Create(REFIID iid, void **object) {
    if (!object)
        return E_POINTER;
    *object = nullptr;
    auto *processor = new (std::nothrow) InputProcessor();
    if (!processor)
        return E_OUTOFMEMORY;
    const HRESULT hr = processor->QueryInterface(iid, object);
    processor->Release();
    return hr;
}

HRESULT InputProcessor::QueryInterface(REFIID iid, void **object) {
    if (!object)
        return E_POINTER;
    *object = nullptr;
    if (iid == IID_IUnknown || iid == __uuidof(ITfTextInputProcessor)) {
        *object = static_cast<ITfTextInputProcessor *>(this);
    } else if (iid == __uuidof(ITfKeyEventSink)) {
        *object = static_cast<ITfKeyEventSink *>(this);
    } else if (iid == __uuidof(ITfCompositionSink)) {
        *object = static_cast<ITfCompositionSink *>(this);
    } else {
        return E_NOINTERFACE;
    }
    AddRef();
    return S_OK;
}

ULONG InputProcessor::AddRef() { return InterlockedIncrement(&references_); }

ULONG InputProcessor::Release() {
    const ULONG count = InterlockedDecrement(&references_);
    if (count == 0)
        delete this;
    return count;
}

HRESULT InputProcessor::Activate(ITfThreadMgr *manager, TfClientId clientId) {
    if (!manager)
        return E_INVALIDARG;
    manager_ = manager;
    manager_->AddRef();
    clientId_ = clientId;

    HRESULT hr = CreateRustSuggester(g_imeModule, &suggester_);
    if (FAILED(hr)) {
        manager_->Release();
        manager_ = nullptr;
        return hr;
    }

    ITfKeystrokeMgr *keystrokes = nullptr;
    hr = manager_->QueryInterface(IID_PPV_ARGS(&keystrokes));
    if (SUCCEEDED(hr)) {
        hr = keystrokes->AdviseKeyEventSink(
            clientId_, static_cast<ITfKeyEventSink *>(this), TRUE);
        keystrokes->Release();
    }
    if (FAILED(hr)) {
        DestroyRustSuggester(&suggester_);
        manager_->Release();
        manager_ = nullptr;
    }
    return hr;
}

HRESULT InputProcessor::Deactivate() {
    HRESULT cleanupResult = S_OK;
    if (manager_) {
        ITfKeystrokeMgr *keystrokes = nullptr;
        if (SUCCEEDED(manager_->QueryInterface(IID_PPV_ARGS(&keystrokes)))) {
            keystrokes->UnadviseKeyEventSink(clientId_);
            keystrokes->Release();
        }

        ITfDocumentMgr *document = nullptr;
        ITfContext *context = nullptr;
        if (SUCCEEDED(manager_->GetFocus(&document)) && document) {
            if (SUCCEEDED(document->GetTop(&context)) && context) {
                cleanupResult = RunEdit(context, kCancel, L"");
                context->Release();
            }
            document->Release();
        } else if (composition_) {
            cleanupResult = E_FAIL;
        }
        manager_->Release();
        manager_ = nullptr;
    }
    clientId_ = TF_CLIENTID_NULL;
    prefix_.clear();
    DestroyRustSuggester(&suggester_);
    if (FAILED(cleanupResult)) {
        OutputDebugStringW(L"Alphabetic IME: unable to end TSF composition\n");
    }
    return cleanupResult;
}

HRESULT InputProcessor::OnSetFocus(BOOL) { return S_OK; }

HRESULT InputProcessor::RunEdit(ITfContext *context, EditAction action,
                                const std::wstring &text) {
    auto *session = new (std::nothrow) EditSession(this, context, action, text);
    if (!session)
        return E_OUTOFMEMORY;
    HRESULT sessionResult = E_FAIL;
    const HRESULT hr = context->RequestEditSession(
        clientId_, session, TF_ES_SYNC | TF_ES_READWRITE, &sessionResult);
    session->Release();
    return FAILED(hr) ? hr : sessionResult;
}

HRESULT InputProcessor::Apply(TfEditCookie cookie, ITfContext *context,
                              EditAction action, const std::wstring &text) {
    if (action == kUpdate && !composition_) {
        TF_SELECTION selection{};
        ULONG fetched = 0;
        HRESULT hr = context->GetSelection(cookie, TF_DEFAULT_SELECTION, 1,
                                           &selection, &fetched);
        if (FAILED(hr) || fetched == 0)
            return FAILED(hr) ? hr : E_FAIL;

        ITfContextComposition *contextComposition = nullptr;
        hr = context->QueryInterface(IID_PPV_ARGS(&contextComposition));
        if (SUCCEEDED(hr)) {
            hr = contextComposition->StartComposition(cookie, selection.range,
                                                      this, &composition_);
            contextComposition->Release();
        }
        selection.range->Release();
        if (FAILED(hr) || !composition_)
            return FAILED(hr) ? hr : E_FAIL;
    }

    if (!composition_)
        return S_OK;
    std::wstring output = text;
    if (action == kCommit) {
        HRESULT hr = SuggestFirst(&suggester_, text, &output);
        if (FAILED(hr))
            return hr;
        if (output.empty())
            output = text;
        const size_t count = (std::min)(text.size(), output.size());
        for (size_t i = 0; i < count; ++i) {
            output[i] = std::iswupper(text[i]) ? std::towupper(output[i])
                                               : std::towlower(output[i]);
        }
    } else if (action == kCancel) {
        output.clear();
    }

    HRESULT hr = SetCompositionText(cookie, context, composition_, output);
    if (FAILED(hr))
        return hr;
    if (action == kUpdate)
        return S_OK;

    ITfComposition *finished = composition_;
    composition_ = nullptr;
    hr = finished->EndComposition(cookie);
    if (SUCCEEDED(hr)) {
        finished->Release();
    } else {
        composition_ = finished;
    }
    return hr;
}

HRESULT InputProcessor::OnCompositionTerminated(TfEditCookie,
                                                ITfComposition *composition) {
    if (composition_ == composition) {
        composition_->Release();
        composition_ = nullptr;
    }
    prefix_.clear();
    return S_OK;
}

HRESULT InputProcessor::OnTestKeyUp(ITfContext *, WPARAM, LPARAM, BOOL *eaten) {
    if (!eaten)
        return E_POINTER;
    *eaten = FALSE;
    return S_OK;
}

HRESULT InputProcessor::OnKeyUp(ITfContext *, WPARAM, LPARAM, BOOL *eaten) {
    if (!eaten)
        return E_POINTER;
    *eaten = FALSE;
    return S_OK;
}

HRESULT InputProcessor::OnPreservedKey(ITfContext *, REFGUID, BOOL *eaten) {
    if (!eaten)
        return E_POINTER;
    *eaten = FALSE;
    return S_OK;
}
