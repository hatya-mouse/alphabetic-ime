#include "../src/ime_ids.h"

#include <msctf.h>
#include <windows.h>

#include <filesystem>
#include <iostream>
#include <string>

namespace {

constexpr LANGID kLanguage = MAKELANGID(LANG_ENGLISH, SUBLANG_ENGLISH_US);

void PrintError(const wchar_t *operation, HRESULT hr) {
    std::wcerr << operation << L" failed (HRESULT 0x" << std::hex
               << static_cast<unsigned long>(hr) << L")\n";
}

std::wstring GuidString(REFGUID guid) {
    wchar_t text[40] = {};
    if (!StringFromGUID2(guid, text, ARRAYSIZE(text)))
        return {};
    return text;
}

HRESULT RegisterComServer(const std::wstring &dllPath) {
    const std::wstring classKeyPath =
        L"Software\\Classes\\CLSID\\" + GuidString(CLSID_AlphabeticIme);
    HKEY key = nullptr;
    LONG status =
        RegCreateKeyExW(HKEY_CURRENT_USER, classKeyPath.c_str(), 0, nullptr, 0,
                        KEY_SET_VALUE, nullptr, &key, nullptr);
    if (status != ERROR_SUCCESS)
        return HRESULT_FROM_WIN32(status);
    constexpr wchar_t description[] = L"Alphabetic IME";
    status = RegSetValueExW(key, nullptr, 0, REG_SZ,
                            reinterpret_cast<const BYTE *>(description),
                            sizeof(description));
    RegCloseKey(key);
    if (status != ERROR_SUCCESS)
        return HRESULT_FROM_WIN32(status);

    const std::wstring serverKeyPath = classKeyPath + L"\\InprocServer32";
    status = RegCreateKeyExW(HKEY_CURRENT_USER, serverKeyPath.c_str(), 0,
                             nullptr, 0, KEY_SET_VALUE, nullptr, &key, nullptr);
    if (status != ERROR_SUCCESS)
        return HRESULT_FROM_WIN32(status);
    status = RegSetValueExW(
        key, nullptr, 0, REG_SZ,
        reinterpret_cast<const BYTE *>(dllPath.c_str()),
        static_cast<DWORD>((dllPath.size() + 1) * sizeof(wchar_t)));
    if (status == ERROR_SUCCESS) {
        constexpr wchar_t threadingModel[] = L"Apartment";
        status = RegSetValueExW(key, L"ThreadingModel", 0, REG_SZ,
                                reinterpret_cast<const BYTE *>(threadingModel),
                                sizeof(threadingModel));
    }
    RegCloseKey(key);
    return HRESULT_FROM_WIN32(status);
}

HRESULT UnregisterProfile(const wchar_t **failedStep = nullptr);

HRESULT RegisterProfile(const wchar_t **failedStep) {
    ITfInputProcessorProfiles *profiles = nullptr;
    *failedStep = L"Create TSF profile manager";
    HRESULT hr =
        CoCreateInstance(CLSID_TF_InputProcessorProfiles, nullptr,
                         CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&profiles));
    if (FAILED(hr))
        return hr;
    *failedStep = L"Register text service with TSF";
    hr = profiles->Register(CLSID_AlphabeticIme);
    if (FAILED(hr)) {
        profiles->Release();
        return hr;
    }
    constexpr wchar_t name[] = L"Alphabetic IME";
    *failedStep = L"Add en-US language profile";
    hr = profiles->AddLanguageProfile(CLSID_AlphabeticIme, kLanguage,
                                      GUID_AlphabeticImeProfile, name,
                                      ARRAYSIZE(name) - 1, nullptr, 0, 0);
    if (FAILED(hr))
        profiles->Unregister(CLSID_AlphabeticIme);
    profiles->Release();
    if (FAILED(hr))
        return hr;

    ITfCategoryMgr *categories = nullptr;
    *failedStep = L"Create TSF category manager";
    hr = CoCreateInstance(CLSID_TF_CategoryMgr, nullptr, CLSCTX_INPROC_SERVER,
                          IID_PPV_ARGS(&categories));
    if (SUCCEEDED(hr)) {
        *failedStep = L"Register keyboard text-service category";
        hr = categories->RegisterCategory(
            CLSID_AlphabeticIme, GUID_TFCAT_TIP_KEYBOARD, CLSID_AlphabeticIme);
        categories->Release();
    }
    if (FAILED(hr))
        UnregisterProfile();
    else
        *failedStep = nullptr;
    return hr;
}

HRESULT UnregisterProfile(const wchar_t **failedStep) {
    HRESULT result = S_OK;
    ITfCategoryMgr *categories = nullptr;
    if (failedStep)
        *failedStep = L"Create TSF category manager for removal";
    HRESULT hr =
        CoCreateInstance(CLSID_TF_CategoryMgr, nullptr, CLSCTX_INPROC_SERVER,
                         IID_PPV_ARGS(&categories));
    if (SUCCEEDED(hr)) {
        if (failedStep)
            *failedStep = L"Unregister keyboard text-service category";
        result = categories->UnregisterCategory(
            CLSID_AlphabeticIme, GUID_TFCAT_TIP_KEYBOARD, CLSID_AlphabeticIme);
        categories->Release();
    } else {
        result = hr;
    }

    ITfInputProcessorProfiles *profiles = nullptr;
    if (SUCCEEDED(result) && failedStep)
        *failedStep = L"Create TSF profile manager for removal";
    hr = CoCreateInstance(CLSID_TF_InputProcessorProfiles, nullptr,
                          CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&profiles));
    if (FAILED(hr))
        return FAILED(result) ? result : hr;
    if (SUCCEEDED(result) && failedStep)
        *failedStep = L"Remove en-US language profile";
    hr = profiles->RemoveLanguageProfile(CLSID_AlphabeticIme, kLanguage,
                                         GUID_AlphabeticImeProfile);
    if (FAILED(hr) && SUCCEEDED(result))
        result = hr;
    if (SUCCEEDED(result) && failedStep)
        *failedStep = L"Unregister text service from TSF";
    hr = profiles->Unregister(CLSID_AlphabeticIme);
    if (FAILED(hr) && SUCCEEDED(result))
        result = hr;
    profiles->Release();
    if (SUCCEEDED(result) && failedStep)
        *failedStep = nullptr;
    return result;
}

HRESULT UnregisterComServer() {
    const std::wstring keyPath =
        L"Software\\Classes\\CLSID\\" + GuidString(CLSID_AlphabeticIme);
    const LONG status = RegDeleteTreeW(HKEY_CURRENT_USER, keyPath.c_str());
    return status == ERROR_FILE_NOT_FOUND ? S_OK : HRESULT_FROM_WIN32(status);
}

} // namespace

int wmain(int argc, wchar_t **argv) {
    if (argc < 2 || (std::wstring(argv[1]) == L"install" && argc != 3) ||
        (std::wstring(argv[1]) != L"install" &&
         std::wstring(argv[1]) != L"uninstall")) {
        std::wcerr << L"Usage: AlphabeticImeRegister install <ime-dll-path>\n"
                      L"       AlphabeticImeRegister uninstall\n";
        return 2;
    }

    const HRESULT init = CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
    if (FAILED(init)) {
        PrintError(L"COM initialization", init);
        return 1;
    }

    HRESULT hr = S_OK;
    const wchar_t *failedStep = nullptr;
    if (std::wstring(argv[1]) == L"install") {
        std::error_code pathError;
        const auto dllPath =
            std::filesystem::absolute(argv[2], pathError).wstring();
        if (pathError ||
            !std::filesystem::is_regular_file(dllPath, pathError)) {
            std::wcerr << L"IME DLL does not exist: " << dllPath << L"\n";
            CoUninitialize();
            return 2;
        }
        failedStep = L"Register COM server";
        hr = RegisterComServer(dllPath);
        if (SUCCEEDED(hr))
            hr = RegisterProfile(&failedStep);
        if (FAILED(hr)) {
            UnregisterProfile();
            UnregisterComServer();
        }
    } else {
        hr = UnregisterProfile(&failedStep);
        const HRESULT registryResult = UnregisterComServer();
        if (SUCCEEDED(hr)) {
            hr = registryResult;
            if (FAILED(hr))
                failedStep = L"Remove COM server registration";
        }
    }

    CoUninitialize();
    if (FAILED(hr)) {
        PrintError(failedStep ? failedStep : L"TSF registration", hr);
        return 1;
    }
    std::wcout << L"TSF profile " << argv[1] << L" succeeded.\n";
    return 0;
}
