#pragma once

#include <msctf.h>
#include <windows.h>

#include <string>

#include "rust_suggester.h"

enum EditAction { kUpdate, kCommit, kCancel };

class InputProcessor final : public ITfTextInputProcessor,
                             public ITfKeyEventSink,
                             public ITfCompositionSink {
public:
    InputProcessor();
    ~InputProcessor();

    HRESULT QueryInterface(REFIID iid, void **object) override;
    ULONG AddRef() override;
    ULONG Release() override;

    HRESULT Activate(ITfThreadMgr *manager, TfClientId clientId) override;
    HRESULT Deactivate() override;
    HRESULT OnSetFocus(BOOL foreground) override;
    HRESULT OnTestKeyDown(ITfContext *context, WPARAM key, LPARAM flags,
                          BOOL *eaten) override;
    HRESULT OnKeyDown(ITfContext *context, WPARAM key, LPARAM flags,
                      BOOL *eaten) override;
    HRESULT OnTestKeyUp(ITfContext *context, WPARAM key, LPARAM flags,
                        BOOL *eaten) override;
    HRESULT OnKeyUp(ITfContext *context, WPARAM key, LPARAM flags,
                    BOOL *eaten) override;
    HRESULT OnPreservedKey(ITfContext *context, REFGUID key,
                           BOOL *eaten) override;
    HRESULT OnCompositionTerminated(TfEditCookie cookie,
                                    ITfComposition *composition) override;

    HRESULT Apply(TfEditCookie cookie, ITfContext *context, EditAction action,
                  const std::wstring &text);
    static HRESULT Create(REFIID iid, void **object);

private:
    HRESULT RunEdit(ITfContext *context, EditAction action,
                    const std::wstring &text);
    HRESULT HandleKey(ITfContext *context, WPARAM key, BOOL *eaten);
    bool IsHandledKey(WPARAM key) const;
    wchar_t CharacterForKey(WPARAM key) const;

    ULONG references_;
    TfClientId clientId_;
    ITfThreadMgr *manager_;
    ITfComposition *composition_;
    RustSuggester suggester_;
    std::wstring prefix_;
};

extern HINSTANCE g_imeModule;
extern long g_serverLocks;
extern long g_objectCount;
