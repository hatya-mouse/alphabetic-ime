# Nudgelet

# English word lists from the OANC

Word lists by Lingevo (lingevo.com).

Contains data derived from the Open American National Corpus (OANC), https://anc.org/data/oanc/

# macOS input method

The input controller loads the Rust `suggest` library and calls its C ABI
directly. While the controller is composing a word, it displays up to nine
prefix matches. Press **Tab** to accept the first suggestion, **Space** to keep
the typed prefix and insert a space, or a number key to choose a displayed
candidate.

For development, launch the input method with the repository as its working
directory and Cargo installed. The Rust library is built and loaded on the
first suggestion request:

```sh
swift run --package-path macos
```

If the working directory is not the repository root, set
`NUDGELET_REPOSITORY_ROOT` to the repository path. A prebuilt library can be
selected with `NUDGELET_SUGGEST_LIBRARY`.

To package the InputMethodKit app and bundled Rust library, run these commands
from the repository root:

```sh
sh macos/package.sh
sh macos/install.sh
```

`package.sh` builds the Swift executable and Rust library, then assembles and
ad-hoc signs `macos/dist/Nudgelet.app`. `install.sh` only copies that app to
`~/Library/Input Methods/Nudgelet.app`. Sign out and back in if macOS does not
refresh the input method, then add Nudgelet under **System Settings → Keyboard
→ Text Input → Edit**. The first addition and selection remain manual.
