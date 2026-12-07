---
title: "minFocusRectOfInterestSize"
path: /documentation/avfoundation/avcapturedevice/minfocusrectofinterestsize
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/minfocusrectofinterestsize
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# minFocusRectOfInterestSize

*Instance Property*

The minimum size you may use when specifying a rectangle of interest.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var minFocusRectOfInterestSize: CGSize { get }
```

## Discussion

The size returned is in normalized coordinates, and depends on the current [`activeFormat`](activeformat.md). If [`isFocusRectOfInterestSupported`](isfocusrectofinterestsupported.md) returns `false`, this property returns { 0, 0 }.

## See Also

### Setting a focus rectangle of interest

- [`isFocusRectOfInterestSupported`](isfocusrectofinterestsupported.md) — Whether the receiver supports focus rectangles of interest.
- [`focusRectOfInterest`](focusrectofinterest.md) — The device’s current focus rectangle of interest, if it has one.
- [`defaultRectForFocusPoint(ofInterest:)`](defaultrectforfocuspoint(ofinterest_)~0fc692.md) — The default rectangle of interest used for a given focus point of interest.
