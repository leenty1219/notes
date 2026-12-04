---
title: "AVAssetSegmentType"
path: /documentation/avfoundation/avassetsegmenttype
url: https://developer.apple.com/documentation/avfoundation/avassetsegmenttype
kind: enum
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# AVAssetSegmentType

*Enumeration*

Constants that define the type of a segment.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
enum AVAssetSegmentType
```

## Topics

### Segment types

- [`AVAssetSegmentType.initialization`](avassetsegmenttype/initialization.md) — An initialization segment type.
- [`AVAssetSegmentType.separable`](avassetsegmenttype/separable.md) — A separable segment type.

### Initializers

- [`init(rawValue:)`](avassetsegmenttype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting a report

- [`segmentType`](avassetsegmentreport/segmenttype.md) — The type of segment data.
- [`trackReports`](avassetsegmentreport/trackreports.md) — The reports for the segment’s track data.
- [`AVAssetSegmentTrackReport`](avassetsegmenttrackreport.md) — An object that provides information on a track in segment data.
