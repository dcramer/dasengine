# The icon

A D cut from flat faces, with a play button as its hole.

| File | For |
|---|---|
| `icon.svg`, `icon-16.png` to `icon-1024.png` | Most places: rounded corners, clear outside of them |
| `icon-full-180.png` | Apple's home screen, which rounds the corners itself |
| `icon-full-192.png`, `icon-full-512.png` | Android and web app manifests |
| `mark.svg`, `mark-512.png` | The D alone, on a background of your own |
| `crates/client/page/favicon.ico` | Browser tabs, with 16, 32 and 48 pixels. Every game gets it, unless its `page.html` has a `<link rel="icon">` |

After a change to an SVG, make the pictures again with `python3 docs/brand/make.py`. It needs Chrome and Pillow.
