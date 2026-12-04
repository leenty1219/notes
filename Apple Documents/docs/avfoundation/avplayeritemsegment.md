---
title: "AVPlayerItemSegment"
path: /documentation/avfoundation/avplayeritemsegment
url: https://developer.apple.com/documentation/avfoundation/avplayeritemsegment
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AVPlayerItemSegment

*Class*

An immutable object that represents a segment of time on the integrated timeline.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
class AVPlayerItemSegment
```

## Topics

### Identifying the type

- [`segmentType`](avplayeritemsegment/segmenttype-swift.property.md) — The type content this segment represents.
- [`AVPlayerItemSegment.SegmentType`](avplayeritemsegment/segmenttype-swift.enum.md) — Constants that specify the type of segment.

### Inspecting the segment

- [`timeMapping`](avplayeritemsegment/timemapping.md) — The time mapping for this segment.
- [`loadedTimeRanges`](avplayeritemsegment/loadedtimeranges-879hc.md) — The time ranges for the segment that have media data is readily available.
- [`startDate`](avplayeritemsegment/startdate.md) — The date at which a segment starts.
- [`interstitialEvent`](avplayeritemsegment/interstitialevent.md) — The associated interstitial event for this segment.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting the snapshot

- [`duration`](avplayeritemintegratedtimelinesnapshot/duration.md) — The total duration of the primary item and scheduled interstitial events.
- [`currentSegment`](avplayeritemintegratedtimelinesnapshot/currentsegment.md) — The currently playing segment.
- [`segments`](avplayeritemintegratedtimelinesnapshot/segments.md) — The segments for this snapshot.
- [`currentTime`](avplayeritemintegratedtimelinesnapshot/currenttime.md) — The current time on the integrated timeline when the system created the snapshot.
- [`currentDate`](avplayeritemintegratedtimelinesnapshot/currentdate.md) — The current date on the integrated timeline when the system created the snapshot.
