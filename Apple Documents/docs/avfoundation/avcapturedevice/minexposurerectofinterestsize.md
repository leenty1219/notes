---
title: "minExposureRectOfInterestSize"
path: /documentation/avfoundation/avcapturedevice/minexposurerectofinterestsize
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/minexposurerectofinterestsize
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# minExposureRectOfInterestSize

*Instance Property*

The minimum size you may use when specifying a rectangle of interest.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var minExposureRectOfInterestSize: CGSize { get }
```

## Discussion

The size returned is in normalized coordinates, and depends on the current [`activeFormat`](activeformat.md). If [`isExposureRectOfInterestSupported`](isexposurerectofinterestsupported.md) returns `false`, this property returns { 0, 0 }.

## See Also

### Setting an exposure rectangle of interest

- [`isExposureRectOfInterestSupported`](isexposurerectofinterestsupported.md) — Whether the device supports exposure rectangles of interest.
- [`exposureRectOfInterest`](exposurerectofinterest.md) — The device’s current exposure rectangle of interest, if it has one.
- [`defaultRectForExposurePoint(ofInterest:)`](defaultrectforexposurepoint(ofinterest_)~d0f638.md) — The default rectangle of interest used for a given exposure point of interest.
