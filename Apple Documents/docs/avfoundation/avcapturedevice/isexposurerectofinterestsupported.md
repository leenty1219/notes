---
title: "isExposureRectOfInterestSupported"
path: /documentation/avfoundation/avcapturedevice/isexposurerectofinterestsupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/isexposurerectofinterestsupported
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# isExposureRectOfInterestSupported

*Instance Property*

Whether the device supports exposure rectangles of interest.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var isExposureRectOfInterestSupported: Bool { get }
```

## Discussion

You may only set the device’s [`exposureRectOfInterest`](exposurerectofinterest.md) property if this property returns `true`.

## See Also

### Setting an exposure rectangle of interest

- [`exposureRectOfInterest`](exposurerectofinterest.md) — The device’s current exposure rectangle of interest, if it has one.
- [`minExposureRectOfInterestSize`](minexposurerectofinterestsize.md) — The minimum size you may use when specifying a rectangle of interest.
- [`defaultRectForExposurePoint(ofInterest:)`](defaultrectforexposurepoint(ofinterest_)~d0f638.md) — The default rectangle of interest used for a given exposure point of interest.
