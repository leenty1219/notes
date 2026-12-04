---
title: "isFocusRectOfInterestSupported"
path: /documentation/avfoundation/avcapturedevice/isfocusrectofinterestsupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/isfocusrectofinterestsupported
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# isFocusRectOfInterestSupported

*Instance Property*

Whether the receiver supports focus rectangles of interest.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var isFocusRectOfInterestSupported: Bool { get }
```

## Discussion

You may only set the device’s [`focusRectOfInterest`](focusrectofinterest.md) property if this property returns `true`.

## See Also

### Setting a focus rectangle of interest

- [`focusRectOfInterest`](focusrectofinterest.md) — The device’s current focus rectangle of interest, if it has one.
- [`minFocusRectOfInterestSize`](minfocusrectofinterestsize.md) — The minimum size you may use when specifying a rectangle of interest.
- [`defaultRectForFocusPoint(ofInterest:)`](defaultrectforfocuspoint(ofinterest_)~0fc692.md) — The default rectangle of interest used for a given focus point of interest.
