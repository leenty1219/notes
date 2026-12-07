---
title: "init()"
path: /documentation/avfoundation/avcapturescreeninput/init()
url: https://developer.apple.com/documentation/avfoundation/avcapturescreeninput/init()
kind: init
module: AVFoundation
platforms: "macOS 10.7+"
---

# init()

*Initializer*

Initializes a capture screen input that provides media data from the main screen.

**Availability:** macOS 10.7+

```swift
init()
```

## Discussion

Using this initializer is equivalent to calling [`init(displayID:)`](init(displayid_)~a22bb9.md) with the result of the [`CGMainDisplayID()`](../../coregraphics/cgmaindisplayid().md) function.

## See Also

### Initializing a capture screen input

- [`init(displayID:)`](init(displayid_)~a22bb9.md) — Initializes a capture screen input that provides media data from the specified display.
