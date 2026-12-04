---
title: "kCVReturnDisplayLinkCallbacksNotSet"
path: /documentation/corevideo/kcvreturndisplaylinkcallbacksnotset
url: https://developer.apple.com/documentation/corevideo/kcvreturndisplaylinkcallbacksnotset
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# kCVReturnDisplayLinkCallbacksNotSet

*Global Variable*

No callback registered for the specified display link. You must set either the output callback or both the render and display callbacks.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
var kCVReturnDisplayLinkCallbacksNotSet: CVReturn { get }
```

## See Also

### Display Link

- [`kCVReturnInvalidDisplay`](kcvreturninvaliddisplay.md) — The display specified when creating a display link is invalid.
- [`kCVReturnDisplayLinkAlreadyRunning`](kcvreturndisplaylinkalreadyrunning.md) — The specified display link is already running.
- [`kCVReturnDisplayLinkNotRunning`](kcvreturndisplaylinknotrunning.md) — The specified display link is not running.
