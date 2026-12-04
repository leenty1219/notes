---
title: "kCVReturnInvalidDisplay"
path: /documentation/corevideo/kcvreturninvaliddisplay
url: https://developer.apple.com/documentation/corevideo/kcvreturninvaliddisplay
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# kCVReturnInvalidDisplay

*Global Variable*

The display specified when creating a display link is invalid.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
var kCVReturnInvalidDisplay: CVReturn { get }
```

## See Also

### Display Link

- [`kCVReturnDisplayLinkAlreadyRunning`](kcvreturndisplaylinkalreadyrunning.md) — The specified display link is already running.
- [`kCVReturnDisplayLinkNotRunning`](kcvreturndisplaylinknotrunning.md) — The specified display link is not running.
- [`kCVReturnDisplayLinkCallbacksNotSet`](kcvreturndisplaylinkcallbacksnotset.md) — No callback registered for the specified display link. You must set either the output callback or both the render and display callbacks.
