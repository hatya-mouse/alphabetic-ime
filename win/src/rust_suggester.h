#pragma once

#include <windows.h>

#include <cstddef>
#include <string>

struct RustSuggester {
    HMODULE module = nullptr;
    void *handle = nullptr;
    void(__cdecl *destroy)(void *) = nullptr;
    char *(__cdecl *suggest)(void *, const char *, const char *,
                             std::size_t) = nullptr;
    void(__cdecl *free_string)(char *) = nullptr;
};

HRESULT CreateRustSuggester(HINSTANCE imeModule, RustSuggester *suggester);
void DestroyRustSuggester(RustSuggester *suggester);
HRESULT SuggestFirst(RustSuggester *suggester, const std::wstring &prefix,
                     std::wstring *word);
