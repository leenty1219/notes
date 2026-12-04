---
title: "kCVReturnDisplayLinkAlreadyRunning"
path: /documentation/corevideo/kcvreturndisplaylinkalreadyrunning
url: https://developer.apple.com/documentation/corevideo/kcvreturndisplaylinkalreadyrunning
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# kCVReturnDisplayLinkAlreadyRunning

*Global Variable*

The specified display link is already running.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
var kCVReturnDisplayLinkAlreadyRunning: CVReturn { get }
```

## See Also

### Display Link

- [`kCVReturnInvalidDisplay`](kcvreturninvaliddisplay.md) — The display specified when creating a display link is invalid.
- [`kCVReturnDisplayLinkNotRunning`](kcvreturndisplaylinknotrunning.md) — The specified display link is not running.
- [`kCVReturnDisplayLinkCallbacksNotSet`](kcvreturndisplaylinkcallbacksnotset.md) — No callback registered for the specified display link. You must set either the output callback or both the render and display callbacks.
