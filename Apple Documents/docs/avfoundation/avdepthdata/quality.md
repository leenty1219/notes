---
title: "AVDepthData.Quality"
path: /documentation/avfoundation/avdepthdata/quality
url: https://developer.apple.com/documentation/avfoundation/avdepthdata/quality
kind: enum
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# AVDepthData.Quality

*Enumeration*

Values indicating the overall quality of a depth data map.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
enum Quality
```

## Topics

### Depth quality values

- [`AVDepthData.Quality.low`](quality/low.md) — The depth map is a poor candidate for rendering high-quality depth effects or reconstructing a 3D scene.
- [`AVDepthData.Quality.high`](quality/high.md) — The depth map is a good candidate for rendering high-quality depth effects or reconstructing a 3D scene.

### Initializers

- [`init(rawValue:)`](quality/init(rawvalue_)~856649.md)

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
- [`AVDepthData.Accuracy`](accuracy.md) — Values indicating the general accuracy of a depth data map.
- [`depthDataQuality`](depthdataquality.md) — The overall quality of the depth map.
