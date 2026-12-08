use crate::{InputContext, Suggester};
use anyhow::Context as _;
use std::{
    ffi::{CStr, CString, c_char, c_void},
    panic::{AssertUnwindSafe, catch_unwind},
    ptr,
};

struct FfiSuggester(Suggester);

/// Creates a suggester handle for use through the C ABI.
///
/// On failure, returns null and writes an allocated error string to `error_out`
/// when it is non-null. The caller must free that string with
/// [`alphabetic_ime_string_free`].
///
/// # Safety
/// If `error_out` is non-null, it must point to a writable pointer slot.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alphabetic_ime_suggester_create(
    error_out: *mut *mut c_char,
) -> *mut c_void {
    if !error_out.is_null() {
        unsafe { *error_out = ptr::null_mut() };
    }

    match catch_unwind(AssertUnwindSafe(Suggester::new)) {
        Ok(Ok(suggester)) => Box::into_raw(Box::new(FfiSuggester(suggester))).cast(),
        Ok(Err(error)) => {
            unsafe { write_error(error_out, error.to_string()) };
            ptr::null_mut()
        }
        Err(_) => {
            unsafe {
                write_error(
                    error_out,
                    "Rust suggester initialization panicked".to_owned(),
                )
            };
            ptr::null_mut()
        }
    }
}

/// Frees a handle created by [`alphabetic_ime_suggester_create`].
///
/// # Safety
/// `handle` must be null or a live handle returned by
/// [`alphabetic_ime_suggester_create`], and must not be used again after this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alphabetic_ime_suggester_destroy(handle: *mut c_void) {
    if !handle.is_null() {
        unsafe { drop(Box::from_raw(handle.cast::<FfiSuggester>())) };
    }
}

/// Suggests up to `max_suggestions` words and returns a JSON response string.
///
/// The response is `{"suggestions":[{"word":"...","score":0.0}]}` or
/// `{"error":"..."}`. The returned string must be released with
/// [`alphabetic_ime_string_free`].
///
/// # Safety
/// `handle` must be a live handle returned by [`alphabetic_ime_suggester_create`].
/// `prefix` and `context_json` must point to valid NUL-terminated UTF-8
/// strings. Calls using the same handle must be serialized by the caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alphabetic_ime_suggester_suggest(
    handle: *mut c_void,
    prefix: *const c_char,
    context_json: *const c_char,
    max_suggestions: usize,
) -> *mut c_char {
    let response = catch_unwind(AssertUnwindSafe(|| {
        if handle.is_null() || prefix.is_null() || context_json.is_null() {
            anyhow::bail!("null argument passed to Rust suggester");
        }

        let prefix = unsafe { CStr::from_ptr(prefix) }
            .to_str()
            .map_err(anyhow::Error::from)?;
        let context_json = unsafe { CStr::from_ptr(context_json) }.to_str()?;
        let context_value: serde_json::Value = serde_json::from_str(context_json)?;
        let context = match context_value {
            array @ serde_json::Value::Array(_) => {
                let preceding_words = serde_json::from_value(array)?;
                let mut context = InputContext::default();
                context.preceding_words = preceding_words;
                context.sentence_start = context.preceding_words.is_empty();
                context
            }
            serde_json::Value::Object(mut object) => {
                let preceding_words = object
                    .remove("precedingWords")
                    .or_else(|| object.remove("preceding_words"))
                    .context("input context is missing precedingWords")?;
                let sentence_start = object
                    .remove("sentenceStart")
                    .or_else(|| object.remove("sentence_start"))
                    .context("input context is missing sentenceStart")?;
                InputContext {
                    preceding_words: serde_json::from_value(preceding_words)?,
                    sentence_start: sentence_start
                        .as_bool()
                        .context("sentenceStart must be a boolean")?,
                }
            }
            _ => anyhow::bail!("input context must be an object or an array"),
        };

        let suggester = unsafe { &*handle.cast::<FfiSuggester>() };
        let suggestions = suggester
            .0
            .suggest_with_scores(&context, &prefix.to_lowercase())
            .into_iter()
            .take(max_suggestions)
            .map(|(word, score)| serde_json::json!({ "word": word, "score": score }))
            .collect::<Vec<_>>();
        Ok::<_, anyhow::Error>(serde_json::json!({ "suggestions": suggestions }).to_string())
    }));

    let response = match response {
        Ok(Ok(response)) => response,
        Ok(Err(error)) => serde_json::json!({ "error": error.to_string() }).to_string(),
        Err(_) => serde_json::json!({ "error": "Rust suggester panicked" }).to_string(),
    };
    CString::new(response)
        .map(CString::into_raw)
        .unwrap_or(ptr::null_mut())
}

/// Frees a string returned by this crate's C ABI.
///
/// # Safety
/// `value` must be null or an unfreed string returned by this crate's C ABI.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alphabetic_ime_string_free(value: *mut c_char) {
    if !value.is_null() {
        unsafe { drop(CString::from_raw(value)) };
    }
}

unsafe fn write_error(error_out: *mut *mut c_char, message: String) {
    if error_out.is_null() {
        return;
    }
    let message = message.replace('\0', "�");
    let error = CString::new(message)
        .map(CString::into_raw)
        .unwrap_or(ptr::null_mut());
    unsafe { *error_out = error };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggestions_respect_the_requested_limit() {
        let prefix = CString::new("apple").unwrap();
        let context = CString::new(r#"{"precedingWords":[],"sentenceStart":true}"#).unwrap();
        let mut create_error = ptr::null_mut();
        let handle = unsafe { alphabetic_ime_suggester_create(&mut create_error) };
        assert!(!handle.is_null());
        assert!(create_error.is_null());

        let count = |limit| {
            let response = unsafe {
                alphabetic_ime_suggester_suggest(handle, prefix.as_ptr(), context.as_ptr(), limit)
            };
            assert!(!response.is_null());
            let json = unsafe { CStr::from_ptr(response) }.to_str().unwrap();
            let suggestions: serde_json::Value = serde_json::from_str(json).unwrap();
            unsafe { alphabetic_ime_string_free(response) };
            suggestions["suggestions"].as_array().unwrap().len()
        };
        assert_eq!(count(0), 0);
        assert_eq!(count(1), 1);
        unsafe { alphabetic_ime_suggester_destroy(handle) };
    }

    #[test]
    fn accepts_the_legacy_preceding_words_array() {
        let prefix = CString::new("apple").unwrap();
        let context = CString::new(r#"["a"]"#).unwrap();
        let mut create_error = ptr::null_mut();
        let handle = unsafe { alphabetic_ime_suggester_create(&mut create_error) };
        assert!(!handle.is_null());

        let response = unsafe {
            alphabetic_ime_suggester_suggest(handle, prefix.as_ptr(), context.as_ptr(), 1)
        };
        assert!(!response.is_null());
        unsafe {
            alphabetic_ime_string_free(response);
            alphabetic_ime_suggester_destroy(handle);
        }
    }
}
