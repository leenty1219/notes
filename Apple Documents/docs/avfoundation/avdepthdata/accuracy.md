---
title: "AVDepthData.Accuracy"
path: /documentation/avfoundation/avdepthdata/accuracy
url: https://developer.apple.com/documentation/avfoundation/avdepthdata/accuracy
kind: enum
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# AVDepthData.Accuracy

*Enumeration*

Values indicating the general accuracy of a depth data map.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
enum Accuracy
```

## Overview

The accuracy of a depth data map is highly dependent on the camera calibration data used to generate it. If the camera’s focal length cannot be precisely determined at the time of capture, a scaling error in the z (depth) plane is introduced. If the camera’s optical center can’t be precisely determined at capture time, a principal point error is introduced, leading to an offset error in the disparity estimate.

These values report the accuracy of a map’s values with respect to its reported units.

## Topics

### Accuracy values

- [`AVDepthData.Accuracy.relative`](accuracy/relative.md) — Values within the depth data map are usable for foreground/background separation, but are not absolutely accurate in the physical world.
- [`AVDepthData.Accuracy.absolute`](accuracy/absolute.md) — Values within the depth map are absolutely accurate within the physical world.

### Initializers

- [`init(rawValue:)`](accuracy/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Evaluating depth data

- [`isDepthDataFiltered`](isdepthdatafiltered.md) — A Boolean value indicating whether the depth map contains temporally smoothed data.
- [`depthDataAccuracy`](depthdataaccuracy.md) — The general accuracy of depth data map values.
- [`depthDataQuality`](depthdataquality.md) — The overall quality of the depth map.
- [`AVDepthData.Quality`](quality.md) — Values indicating the overall quality of a depth data map.
