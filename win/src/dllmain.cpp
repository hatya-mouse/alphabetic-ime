#include "ime_ids.h"
#include "ime_service.h"

#include <new>

HINSTANCE g_imeModule = nullptr;
long g_serverLocks = 0;
long g_objectCount = 0;

namespace {

class ClassFactory final : public IClassFactory {
public:
    ClassFactory() : references_(1) { InterlockedIncrement(&g_objectCount); }
    ~ClassFactory() { InterlockedDecrement(&g_objectCount); }

    HRESULT QueryInterface(REFIID iid, void **object) override {
        if (!object)
            return E_POINTER;
        *object = nullptr;
        if (iid != IID_IUnknown && iid != IID_IClassFactory) {
            return E_NOINTERFACE;
        }
        *object = static_cast<IClassFactory *>(this);
        AddRef();
        return S_OK;
    }

    ULONG AddRef() override { return InterlockedIncrement(&references_); }
    ULONG Release() override {
        const ULONG count = InterlockedDecrement(&references_);
        if (count == 0)
            delete this;
        return count;
    }

    HRESULT CreateInstance(IUnknown *outer, REFIID iid,
                           void **object) override {
        if (outer)
            return CLASS_E_NOAGGREGATION;
        return InputProcessor::Create(iid, object);
    }

    HRESULT LockServer(BOOL lock) override {
        if (lock) {
            InterlockedIncrement(&g_serverLocks);
        } else {
            InterlockedDecrement(&g_serverLocks);
        }
        return S_OK;
    }

private:
    volatile LONG references_;
};

} // namespace

BOOL WINAPI DllMain(HINSTANCE instance, DWORD reason, LPVOID) {
    if (reason == DLL_PROCESS_ATTACH) {
        g_imeModule = instance;
        DisableThreadLibraryCalls(instance);
    }
    return TRUE;
}

extern "C" __declspec(dllexport) HRESULT __stdcall
DllGetClassObject(REFCLSID classId, REFIID iid, void **object) {
    if (classId != CLSID_AlphabeticIme)
        return CLASS_E_CLASSNOTAVAILABLE;
    auto *factory = new (std::nothrow) ClassFactory();
    if (!factory)
        return E_OUTOFMEMORY;
    const HRESULT hr = factory->QueryInterface(iid, object);
    factory->Release();
    return hr;
}

extern "C" __declspec(dllexport) HRESULT __stdcall DllCanUnloadNow() {
    return g_objectCount == 0 && g_serverLocks == 0 ? S_OK : S_FALSE;
}
