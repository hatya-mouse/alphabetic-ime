#include "rust_suggester.h"

#include <cstdint>
#include <cstring>
#include <filesystem>
#include <string>
#include <string_view>
#include <utility>

namespace {

HRESULT Utf8ToWide(const char *value, std::wstring *result) {
    if (!value || !result)
        return E_POINTER;
    if (!*value) {
        result->clear();
        return S_OK;
    }
    const int size = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, value,
                                         -1, nullptr, 0);
    if (size <= 0)
        return HRESULT_FROM_WIN32(GetLastError());
    std::wstring converted(static_cast<size_t>(size), L'\0');
    if (!MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, value, -1,
                             converted.data(), size)) {
        return HRESULT_FROM_WIN32(GetLastError());
    }
    converted.resize(static_cast<size_t>(size - 1));
    *result = std::move(converted);
    return S_OK;
}

HRESULT WideToUtf8(const std::wstring &value, std::string *result) {
    const int size =
        WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, value.c_str(), -1,
                            nullptr, 0, nullptr, nullptr);
    if (size <= 0)
        return HRESULT_FROM_WIN32(GetLastError());
    std::string converted(static_cast<size_t>(size), '\0');
    if (!WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, value.c_str(), -1,
                             converted.data(), size, nullptr, nullptr)) {
        return HRESULT_FROM_WIN32(GetLastError());
    }
    converted.resize(static_cast<size_t>(size - 1));
    *result = std::move(converted);
    return S_OK;
}

std::wstring ErrorMessage(const char *error) {
    std::wstring message;
    if (FAILED(Utf8ToWide(error, &message)))
        message = L"invalid UTF-8 error";
    return L"Rust suggester: " + message;
}

void Log(const std::wstring &message) {
    OutputDebugStringW((message + L"\n").c_str());
}

void SkipWhitespace(std::string_view json, std::size_t *position) {
    while (*position < json.size() &&
           (json[*position] == ' ' || json[*position] == '\t' ||
            json[*position] == '\r' || json[*position] == '\n')) {
        ++*position;
    }
}

bool Consume(std::string_view json, std::size_t *position, char expected) {
    SkipWhitespace(json, position);
    if (*position >= json.size() || json[*position] != expected)
        return false;
    ++*position;
    return true;
}

bool ReadHexQuad(std::string_view json, std::size_t *position,
                 uint32_t *value) {
    if (*position + 4 > json.size())
        return false;
    *value = 0;
    for (int i = 0; i < 4; ++i) {
        const char digit = json[(*position)++];
        *value <<= 4;
        if (digit >= '0' && digit <= '9') {
            *value |= static_cast<uint32_t>(digit - '0');
        } else if (digit >= 'a' && digit <= 'f') {
            *value |= static_cast<uint32_t>(digit - 'a' + 10);
        } else if (digit >= 'A' && digit <= 'F') {
            *value |= static_cast<uint32_t>(digit - 'A' + 10);
        } else {
            return false;
        }
    }
    return true;
}

void AppendUtf8(uint32_t codepoint, std::string *output) {
    if (codepoint <= 0x7f) {
        output->push_back(static_cast<char>(codepoint));
    } else if (codepoint <= 0x7ff) {
        output->push_back(static_cast<char>(0xc0 | (codepoint >> 6)));
        output->push_back(static_cast<char>(0x80 | (codepoint & 0x3f)));
    } else if (codepoint <= 0xffff) {
        output->push_back(static_cast<char>(0xe0 | (codepoint >> 12)));
        output->push_back(static_cast<char>(0x80 | ((codepoint >> 6) & 0x3f)));
        output->push_back(static_cast<char>(0x80 | (codepoint & 0x3f)));
    } else {
        output->push_back(static_cast<char>(0xf0 | (codepoint >> 18)));
        output->push_back(static_cast<char>(0x80 | ((codepoint >> 12) & 0x3f)));
        output->push_back(static_cast<char>(0x80 | ((codepoint >> 6) & 0x3f)));
        output->push_back(static_cast<char>(0x80 | (codepoint & 0x3f)));
    }
}

bool ReadJsonString(std::string_view json, std::size_t *position,
                    std::string *output) {
    if (!Consume(json, position, '"'))
        return false;
    output->clear();
    while (*position < json.size()) {
        const unsigned char value =
            static_cast<unsigned char>(json[(*position)++]);
        if (value == '"')
            return true;
        if (value < 0x20)
            return false;
        if (value != '\\') {
            output->push_back(static_cast<char>(value));
            continue;
        }
        if (*position >= json.size())
            return false;
        const char escape = json[(*position)++];
        switch (escape) {
        case '"':
            output->push_back('"');
            break;
        case '\\':
            output->push_back('\\');
            break;
        case '/':
            output->push_back('/');
            break;
        case 'b':
            output->push_back('\b');
            break;
        case 'f':
            output->push_back('\f');
            break;
        case 'n':
            output->push_back('\n');
            break;
        case 'r':
            output->push_back('\r');
            break;
        case 't':
            output->push_back('\t');
            break;
        case 'u': {
            uint32_t codepoint = 0;
            if (!ReadHexQuad(json, position, &codepoint))
                return false;
            if (codepoint >= 0xd800 && codepoint <= 0xdbff) {
                if (*position + 2 > json.size() ||
                    json[(*position)++] != '\\' || json[(*position)++] != 'u') {
                    return false;
                }
                uint32_t low = 0;
                if (!ReadHexQuad(json, position, &low) || low < 0xdc00 ||
                    low > 0xdfff) {
                    return false;
                }
                codepoint =
                    0x10000 + ((codepoint - 0xd800) << 10) + (low - 0xdc00);
            } else if (codepoint >= 0xdc00 && codepoint <= 0xdfff) {
                return false;
            }
            AppendUtf8(codepoint, output);
            break;
        }
        default:
            return false;
        }
    }
    return false;
}

bool ReadFirstSuggestion(std::string_view json, std::string *word,
                         std::wstring *error) {
    std::size_t position = 0;
    std::string key;
    if (!Consume(json, &position, '{') ||
        !ReadJsonString(json, &position, &key) ||
        !Consume(json, &position, ':')) {
        return false;
    }
    if (key == "error") {
        std::string message;
        if (!ReadJsonString(json, &position, &message))
            return false;
        if (FAILED(Utf8ToWide(message.c_str(), error))) {
            *error = L"Rust suggester returned an error";
        }
        return false;
    }
    if (key != "suggestions" || !Consume(json, &position, '['))
        return false;
    if (Consume(json, &position, ']')) {
        word->clear();
        return true;
    }
    if (!Consume(json, &position, '{'))
        return false;

    while (ReadJsonString(json, &position, &key) &&
           Consume(json, &position, ':')) {
        if (key == "word")
            return ReadJsonString(json, &position, word);
        if (key != "score")
            return false;
        SkipWhitespace(json, &position);
        const std::size_t start = position;
        while (position < json.size() &&
               (json[position] == '-' || json[position] == '+' ||
                json[position] == '.' || json[position] == 'e' ||
                json[position] == 'E' ||
                (json[position] >= '0' && json[position] <= '9'))) {
            ++position;
        }
        if (position == start)
            return false;
        SkipWhitespace(json, &position);
        if (position < json.size() && json[position] == '}')
            return false;
        if (!Consume(json, &position, ','))
            return false;
    }
    return false;
}

} // namespace

HRESULT CreateRustSuggester(HINSTANCE imeModule, RustSuggester *suggester) {
    if (!suggester)
        return E_POINTER;

    wchar_t modulePath[MAX_PATH] = {};
    const DWORD length = GetModuleFileNameW(imeModule, modulePath, MAX_PATH);
    if (length == 0 || length == MAX_PATH)
        return HRESULT_FROM_WIN32(GetLastError());

    const auto dllPath =
        std::filesystem::path(modulePath).parent_path() / L"suggest.dll";
    HMODULE rustModule = LoadLibraryExW(dllPath.c_str(), nullptr,
                                        LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR |
                                            LOAD_LIBRARY_SEARCH_DEFAULT_DIRS);
    if (!rustModule)
        return HRESULT_FROM_WIN32(GetLastError());

    auto create = reinterpret_cast<void *(__cdecl *)(char **)>(
        GetProcAddress(rustModule, "alphabetic_ime_suggester_create"));
    suggester->destroy = reinterpret_cast<void(__cdecl *)(void *)>(
        GetProcAddress(rustModule, "alphabetic_ime_suggester_destroy"));
    suggester->suggest = reinterpret_cast<char *(
        __cdecl *)(void *, const char *, const char *, std::size_t)>(
        GetProcAddress(rustModule, "alphabetic_ime_suggester_suggest"));
    suggester->free_string = reinterpret_cast<void(__cdecl *)(char *)>(
        GetProcAddress(rustModule, "alphabetic_ime_string_free"));
    if (!create || !suggester->destroy || !suggester->suggest ||
        !suggester->free_string) {
        FreeLibrary(rustModule);
        *suggester = {};
        return HRESULT_FROM_WIN32(ERROR_PROC_NOT_FOUND);
    }

    char *error = nullptr;
    suggester->handle = create(&error);
    if (error) {
        Log(ErrorMessage(error));
        suggester->free_string(error);
    }
    if (!suggester->handle) {
        FreeLibrary(rustModule);
        *suggester = {};
        return E_FAIL;
    }
    suggester->module = rustModule;
    return S_OK;
}

void DestroyRustSuggester(RustSuggester *suggester) {
    if (!suggester)
        return;
    if (suggester->handle && suggester->destroy) {
        suggester->destroy(suggester->handle);
    }
    if (suggester->module)
        FreeLibrary(suggester->module);
    *suggester = {};
}

HRESULT SuggestFirst(RustSuggester *suggester, const std::wstring &prefix,
                     std::wstring *word) {
    if (!suggester || !word || !suggester->handle)
        return E_POINTER;
    std::string utf8;
    HRESULT hr = WideToUtf8(prefix, &utf8);
    if (FAILED(hr))
        return hr;

    char *response =
        suggester->suggest(suggester->handle, utf8.c_str(), "[]", 1);
    if (!response)
        return E_FAIL;
    std::string utf8Word;
    std::wstring error;
    const bool parsed = ReadFirstSuggestion(response, &utf8Word, &error);
    suggester->free_string(response);
    if (!parsed) {
        Log(error.empty() ? L"Invalid Rust suggester response" : error);
        return E_FAIL;
    }
    if (utf8Word.empty()) {
        word->clear();
        return S_OK;
    }
    hr = Utf8ToWide(utf8Word.c_str(), word);
    if (FAILED(hr))
        return hr;
    return S_OK;
}
