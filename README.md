# XClean

<img src=".github/assets/xclean-preview.png" alt="XClean application preview" width="960">

A lightweight desktop window for X on Windows.

## Overview

XClean provides a compact native window for viewing X through the official web interface.

## Highlights

- Native Windows interface
- Uses Microsoft Edge WebView2
- Low application overhead
- Restricted HTTPS navigation
- DOM cleanup for supported promoted containers

## Requirements

- Windows 10 or newer
- Microsoft Edge WebView2
- Rust
- Microsoft C++ Build Tools

## Build

```powershell
cargo build --release
```

The executable is generated at:

```text
target\release\xclean.exe
```

## Privacy

XClean does not operate a separate tracking service. It opens X directly and applies local page cleanup.

X and X Corp. may still collect data according to their own policies and account settings.

## License

Copyright (c) 2026 AKA-CAPTAIN

Licensed under the MIT License. See [LICENSE](LICENSE).

## Trademark Notice

X and Twitter are trademarks of X Corp. and their respective owners. XClean is an independent project and is not affiliated with, endorsed by, or sponsored by X Corp.
