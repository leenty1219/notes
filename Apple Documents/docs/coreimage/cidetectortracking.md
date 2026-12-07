---
title: "CIDetectorTracking"
path: /documentation/coreimage/cidetectortracking
url: https://developer.apple.com/documentation/coreimage/cidetectortracking
kind: var
module: Core Image
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS, visionOS 1.0+"
---

# CIDetectorTracking

*Global Variable*

A key used to enable or disable face tracking for the detector. Use this option when you want to track faces across frames in a video.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS, visionOS 1.0+

```swift
let CIDetectorTracking: String
```

## See Also

### Constants

- [`CIDetectorAccuracy`](cidetectoraccuracy.md) — A key used to specify the desired accuracy for the detector.
- [`CIDetectorMinFeatureSize`](cidetectorminfeaturesize.md) — A key used to specify the minimum size that the detector will recognize as a feature.
- [`CIDetectorNumberOfAngles`](cidetectornumberofangles.md) — The number of perspectives to use for detecting a face in video input.
- [`CIDetectorMaxFeatureCount`](cidetectormaxfeaturecount.md) — The key to the configuration dictionary whose value represents the maximum number of features the detector should return.
