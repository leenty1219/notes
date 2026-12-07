---
title: "AVPlaybackUserInterfaceTimelineSegment"
path: /documentation/avkit/avplaybackuserinterfacetimelinesegment
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacetimelinesegment
kind: class
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfaceTimelineSegment

*Class*

Represents a contiguous segment of timeline content with specific playback characteristics.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
class AVPlaybackUserInterfaceTimelineSegment
```

## Overview

Timeline segments divide media content into distinct regions, each with its own classification and behavior rules. Segments are typically used to distinguish between primary content and auxiliary content such as advertisements or bonus material, and to control whether users can seek or skip through specific portions of the timeline.

## Topics

### Initializers

- [`init(coder:)`](avplaybackuserinterfacetimelinesegment/init(coder_)~4dd5ba.md)
- [`init(timeRange:segmentType:marked:requiresLinearPlayback:identifier:)`](avplaybackuserinterfacetimelinesegment/init(timerange_segmenttype_marked_requireslinearplayback_identifier_)~04e9fe.md) — Initializes a new timeline segment with the specified characteristics.

### Instance Properties

- [`identifier`](avplaybackuserinterfacetimelinesegment/identifier.md) — Optional external identifier for tracking or analytics purposes. May correspond to advertisement IDs, chapter markers, or other external systems.
- [`isMarked`](avplaybackuserinterfacetimelinesegment/ismarked.md) — Indicates whether this segment should be visually highlighted or marked in the timeline UI.
- [`requiresLinearPlayback`](avplaybackuserinterfacetimelinesegment/requireslinearplayback.md) — Indicates whether this segment must be played sequentially without seeking or skipping. Typically used for advertisements or important announcements.
- [`segmentType`](avplaybackuserinterfacetimelinesegment/segmenttype.md) — The type of content within this segment, indicating whether it is primary program content or a specific category of auxiliary content.
- [`timeRange`](avplaybackuserinterfacetimelinesegment/timerange.md) — The time range defining the segment’s position and duration within the overall timeline.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Timeline and segments

- [`AVPlaybackUserInterfaceTimeControllable`](avplaybackuserinterfacetimecontrollable-50vcy.md) — Provides time control and navigation capabilities for media content.
- [`AVPlaybackUserInterfacePlaybackPosition`](avplaybackuserinterfaceplaybackposition.md) — A snapshot comprising a playback position recorded at a known host time and the rate of position advancement.
- [`AVPlaybackUserInterfaceTimelineSegmentType`](avplaybackuserinterfacetimelinesegmenttype.md) — Describes the type of content within a timeline segment.
