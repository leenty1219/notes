---
title: "AVPlaybackUserInterfaceTimelineSegmentType"
path: /documentation/avkit/avplaybackuserinterfacetimelinesegmenttype
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacetimelinesegmenttype
kind: enum
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfaceTimelineSegmentType

*Enumeration*

Describes the type of content within a timeline segment.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
enum AVPlaybackUserInterfaceTimelineSegmentType
```

## Topics

### Enumeration Cases

- [`AVPlaybackUserInterfaceTimelineSegmentType.advertisement`](avplaybackuserinterfacetimelinesegmenttype/advertisement.md) — The segment contains an advertisement.
- [`AVPlaybackUserInterfaceTimelineSegmentType.bonus`](avplaybackuserinterfacetimelinesegmenttype/bonus.md) — The segment contains bonus content, such as a post-credits scene or supplemental material.
- [`AVPlaybackUserInterfaceTimelineSegmentType.credits`](avplaybackuserinterfacetimelinesegmenttype/credits.md) — The segment contains end credits.
- [`AVPlaybackUserInterfaceTimelineSegmentType.intro`](avplaybackuserinterfacetimelinesegmenttype/intro.md) — The segment contains an opening title sequence.
- [`AVPlaybackUserInterfaceTimelineSegmentType.other`](avplaybackuserinterfacetimelinesegmenttype/other.md) — The segment contains auxiliary content of an unspecified type.
- [`AVPlaybackUserInterfaceTimelineSegmentType.primary`](avplaybackuserinterfacetimelinesegmenttype/primary.md) — The segment contains primary program content.
- [`AVPlaybackUserInterfaceTimelineSegmentType.recap`](avplaybackuserinterfacetimelinesegmenttype/recap.md) — The segment contains a recap of previous content.
- [`AVPlaybackUserInterfaceTimelineSegmentType.trailer`](avplaybackuserinterfacetimelinesegmenttype/trailer.md) — The segment contains a trailer or preview for other content.

### Initializers

- [`init(rawValue:)`](avplaybackuserinterfacetimelinesegmenttype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Timeline and segments

- [`AVPlaybackUserInterfaceTimeControllable`](avplaybackuserinterfacetimecontrollable-50vcy.md) — Provides time control and navigation capabilities for media content.
- [`AVPlaybackUserInterfacePlaybackPosition`](avplaybackuserinterfaceplaybackposition.md) — A snapshot comprising a playback position recorded at a known host time and the rate of position advancement.
- [`AVPlaybackUserInterfaceTimelineSegment`](avplaybackuserinterfacetimelinesegment.md) — Represents a contiguous segment of timeline content with specific playback characteristics.
