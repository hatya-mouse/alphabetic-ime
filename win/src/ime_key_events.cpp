#include "ime_service.h"

bool InputProcessor::IsHandledKey(WPARAM key) const {
    if (!prefix_.empty() && key != VK_SHIFT && key != VK_LSHIFT &&
        key != VK_RSHIFT && key != VK_CAPITAL) {
        return true;
    }
    return CharacterForKey(key) != L'\0' ||
           (key == VK_BACK && !prefix_.empty()) ||
           ((key == VK_RETURN || key == VK_SPACE || key == VK_ESCAPE) &&
            !prefix_.empty());
}

wchar_t InputProcessor::CharacterForKey(WPARAM key) const {
    if (key >= '0' && key <= '9') {
        if (GetKeyState(VK_SHIFT) & 0x8000)
            return L'\0';
        return static_cast<wchar_t>(key);
    }
    if (key < 'A' || key > 'Z')
        return L'\0';
    const bool shift = (GetKeyState(VK_SHIFT) & 0x8000) != 0;
    const bool caps = (GetKeyState(VK_CAPITAL) & 1) != 0;
    const bool upper = shift != caps;
    return static_cast<wchar_t>(upper ? key : key + ('a' - 'A'));
}

HRESULT InputProcessor::OnTestKeyDown(ITfContext *, WPARAM key, LPARAM,
                                      BOOL *eaten) {
    if (!eaten)
        return E_POINTER;
    *eaten = IsHandledKey(key) ? TRUE : FALSE;
    return S_OK;
}

HRESULT InputProcessor::OnKeyDown(ITfContext *context, WPARAM key, LPARAM,
                                  BOOL *eaten) {
    if (!eaten)
        return E_POINTER;
    return HandleKey(context, key, eaten);
}

HRESULT InputProcessor::HandleKey(ITfContext *context, WPARAM key,
                                  BOOL *eaten) {
    *eaten = FALSE;
    if (!context || !IsHandledKey(key))
        return S_OK;
    if (key == VK_SHIFT || key == VK_LSHIFT || key == VK_RSHIFT ||
        key == VK_CAPITAL) {
        return S_OK;
    }
    *eaten = TRUE;

    const std::wstring oldPrefix = prefix_;
    EditAction action = kUpdate;
    bool passToClient = false;
    const bool commandModifier =
        (GetKeyState(VK_CONTROL) & 0x8000) || (GetKeyState(VK_MENU) & 0x8000) ||
        (GetKeyState(VK_LWIN) & 0x8000) || (GetKeyState(VK_RWIN) & 0x8000);
    if (commandModifier ||
        (CharacterForKey(key) == L'\0' && key != VK_BACK && key != VK_RETURN &&
         key != VK_SPACE && key != VK_ESCAPE)) {
        action = kCommit;
        passToClient = true;
    } else if (const wchar_t character = CharacterForKey(key)) {
        prefix_.push_back(character);
    } else if (key == VK_BACK) {
        prefix_.pop_back();
    } else if (key == VK_ESCAPE) {
        prefix_.clear();
        action = kCancel;
    } else {
        action = kCommit;
    }

    if (action == kUpdate && prefix_.empty())
        action = kCancel;
    const HRESULT hr = RunEdit(context, action, prefix_);
    if (FAILED(hr)) {
        prefix_ = oldPrefix;
        OutputDebugStringW(L"Alphabetic IME: TSF edit session failed\n");
    } else if (action != kUpdate) {
        prefix_.clear();
        if (passToClient)
            *eaten = FALSE;
    }
    return S_OK;
}
