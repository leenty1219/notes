---
title: "AVPlayerItemSegment.SegmentType"
path: /documentation/avfoundation/avplayeritemsegment/segmenttype-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avplayeritemsegment/segmenttype-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AVPlayerItemSegment.SegmentType

*Enumeration*

Constants that specify the type of segment.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
enum SegmentType
```

## Topics

### Segment types

- [`AVPlayerItemSegment.SegmentType.primary`](segmenttype-swift.enum/primary.md) — A segment that represents playback of a primary item.
- [`AVPlayerItemSegment.SegmentType.interstitial`](segmenttype-swift.enum/interstitial.md) — A segment that represents playback of an interstitial event.

### Initializers

- [`init(rawValue:)`](segmenttype-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Identifying the type

- [`segmentType`](segmenttype-swift.property.md) — The type content this segment represents.
