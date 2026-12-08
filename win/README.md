# Windows IME

This is the first TSF implementation. It builds an in-process text service DLL
and a separate per-user registration utility. The initial input flow accepts
English A-Z and 0-9, displays the active prefix as a TSF composition, commits
the highest-ranked Rust suggestion on Space or Enter, removes a character on
Backspace, and cancels on Escape.

There is no candidate-list UI or candidate cycling yet. Key mapping is limited
to the English virtual-key layout. The Rust suggester currently receives an
empty preceding-word context.

## Build (Windows x64)

Use Visual Studio 2022 Build Tools with the C++ workload and Windows SDK,
CMake, and Rust with the MSVC target installed:

```powershell
rustup target add x86_64-pc-windows-msvc
cmake -S win -B win/build -G "Visual Studio 17 2022" -A x64
cmake --build win/build --config Release
```

The build produces `AlphabeticIme.dll`, `suggest.dll`, and
`AlphabeticImeRegister.exe` in the build output directory. Register the
language profile for the current user from a regular (non-elevated) PowerShell
session:

```powershell
.\win\build\Release\AlphabeticImeRegister.exe install .\win\build\Release\AlphabeticIme.dll
```

To remove the profile:

```powershell
.\win\build\Release\AlphabeticImeRegister.exe uninstall
```

After installation, sign out and back in if the language profile is not
immediately visible in Windows input settings.
