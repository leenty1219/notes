---
title: "AVPlaybackUserInterfacePlaybackPosition"
path: /documentation/avkit/avplaybackuserinterfaceplaybackposition
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfaceplaybackposition
kind: class
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfacePlaybackPosition

*Class*

A snapshot comprising a playback position recorded at a known host time and the rate of position advancement.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
class AVPlaybackUserInterfacePlaybackPosition
```

## Overview

All three fields must be captured atomically by the conformer.

## Topics

### Initializers

- [`init(coder:)`](avplaybackuserinterfaceplaybackposition/init(coder_)~4dd5ba.md)
- [`init(position:hostTime:rate:)`](avplaybackuserinterfaceplaybackposition/init(position_hosttime_rate_)~8f2831.md) — Creates a new playback position snapshot.

### Instance Properties

- [`hostTime`](avplaybackuserinterfaceplaybackposition/hosttime.md) — The mach host time at which `position` was accurate.
- [`position`](avplaybackuserinterfaceplaybackposition/position.md) — The playback position at the time of the snapshot.
- [`rate`](avplaybackuserinterfaceplaybackposition/rate.md) — The rate of position advancement at the time of the snapshot. Zero when paused; negative during reverse scan.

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
- [`AVPlaybackUserInterfaceTimelineSegment`](avplaybackuserinterfacetimelinesegment.md) — Represents a contiguous segment of timeline content with specific playback characteristics.
- [`AVPlaybackUserInterfaceTimelineSegmentType`](avplaybackuserinterfacetimelinesegmenttype.md) — Describes the type of content within a timeline segment.
