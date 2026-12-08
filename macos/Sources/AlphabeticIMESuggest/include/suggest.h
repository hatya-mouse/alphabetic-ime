#ifndef NUDGELET_SUGGEST_H
#define NUDGELET_SUGGEST_H

#include <stddef.h>

/// @brief Creates a suggester handle.
/// @param error_out Pointer to a char pointer that stores the error message if
/// creation fails.
/// @return A pointer to the newly created suggester handle.
void *alphabetic_ime_suggester_create(char **error_out);

/// @brief Destroys a suggester handle.
/// @param handle The suggester handle to destroy.
void alphabetic_ime_suggester_destroy(void *handle);

/// @brief Suggests completions based on the given prefix and preceding words.
/// @param handle The suggester handle.
/// @param prefix The prefix string for which suggestions are to be generated.
/// @param preceding_words_json A JSON string representing the preceding words
/// context.
/// @param max_suggestions Maximum number of suggestions to return.
/// @return A pointer to the suggested completions. The caller must free the
/// returned string later using `alphabetic_ime_string_free`.
char *alphabetic_ime_suggester_suggest(void *handle, const char *prefix,
                                       const char *preceding_words_json,
                                       size_t max_suggestions);

/// @brief Frees a string returned by alphabetic_ime_suggest.
/// @param value Pointer to the string to be freed.
void alphabetic_ime_string_free(char *value);

#endif
