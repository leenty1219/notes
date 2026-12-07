---
title: "init(displayID:)"
path: /documentation/avfoundation/avcapturescreeninput/init(displayid:)
url: https://developer.apple.com/documentation/avfoundation/avcapturescreeninput/init(displayid:)
kind: init
module: AVFoundation
platforms: "macOS 10.7+"
---

# init(displayID:)

*Initializer*

Initializes a capture screen input that provides media data from the specified display.

**Availability:** macOS 10.7+

```swift
init?(displayID: CGDirectDisplayID)
```

## Parameters

- `displayID`: The ID of the display from which to capture video.

  `CGDirectDisplayID` is defined in `<CoreGraphics/CGDirectDisplay.h>`.

## Return Value

A capture screen input initialized to provide media data from a given display. If the display cannot be used (because it is not available on the system, for example), returns `nil`.

## See Also

### Initializing a capture screen input

- [`init()`](init().md) — Initializes a capture screen input that provides media data from the main screen.
