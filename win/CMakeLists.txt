cmake_minimum_required(VERSION 3.24)
project(AlphabeticImeWindows LANGUAGES CXX)

if(NOT WIN32)
    message(FATAL_ERROR "The Windows IME must be built with the Windows SDK.")
endif()

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(RUST_TARGET "x86_64-pc-windows-msvc" CACHE STRING "Rust target triple")
find_program(CARGO_EXECUTABLE cargo REQUIRED)

set(RUST_DLL
    "${CMAKE_CURRENT_SOURCE_DIR}/../core/target/${RUST_TARGET}/release/suggest.dll")
file(GLOB_RECURSE RUST_SOURCES CONFIGURE_DEPENDS
    "${CMAKE_CURRENT_SOURCE_DIR}/../core/crates/*.rs"
    "${CMAKE_CURRENT_SOURCE_DIR}/../core/crates/*/Cargo.toml"
    "${CMAKE_CURRENT_SOURCE_DIR}/../core/Cargo.toml"
    "${CMAKE_CURRENT_SOURCE_DIR}/../core/Cargo.lock"
    "${CMAKE_CURRENT_SOURCE_DIR}/../data/generated/*")
add_custom_command(
    OUTPUT "${RUST_DLL}"
    COMMAND "${CARGO_EXECUTABLE}" build
        --manifest-path "${CMAKE_CURRENT_SOURCE_DIR}/../core/crates/suggest/Cargo.toml"
        --release
        --target "${RUST_TARGET}"
    DEPENDS ${RUST_SOURCES}
    WORKING_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}/.."
    VERBATIM)
add_custom_target(rust_suggester DEPENDS "${RUST_DLL}")

add_library(AlphabeticIme SHARED
    src/AlphabeticIme.def
    src/dllmain.cpp
    src/ime_key_events.cpp
    src/ime_service.cpp
    src/rust_suggester.cpp)
target_include_directories(AlphabeticIme PRIVATE src)
target_link_libraries(AlphabeticIme PRIVATE msctf ole32 advapi32 user32 uuid)
add_dependencies(AlphabeticIme rust_suggester)
set_target_properties(AlphabeticIme PROPERTIES PREFIX "")
add_custom_command(TARGET AlphabeticIme POST_BUILD
    COMMAND "${CMAKE_COMMAND}" -E copy_if_different
        "${RUST_DLL}" "$<TARGET_FILE_DIR:AlphabeticIme>/suggest.dll")

add_executable(AlphabeticImeRegister tools/register.cpp)
target_link_libraries(AlphabeticImeRegister PRIVATE msctf ole32 advapi32 uuid)
