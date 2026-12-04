---
title: "new"
path: /documentation/avfoundation/avcapturescreeninput/new
url: https://developer.apple.com/documentation/avfoundation/avcapturescreeninput/new
kind: method
module: AVFoundation
platforms: "macOS 10.7+"
---

# new

*Type Method*

Creates a capture screen input that provides media data from the main screen.

**Availability:** macOS 10.7+

```occ
+ (instancetype) new;
```

## Discussion

Using this method is equivalent to calling [`init(displayID:)`](init(displayid_)~a22bb9.md) with the result of the [`CGMainDisplayID()`](../../coregraphics/cgmaindisplayid().md) function.

## See Also

### Initializing a capture screen input

- [`init(displayID:)`](init(displayid_)~a22bb9.md) — Initializes a capture screen input that provides media data from the specified display.
- [`init()`](init().md) — Initializes a capture screen input that provides media data from the main screen.
