---
title: "AVPlayerItemIntegratedTimelineSnapshot"
path: /documentation/avfoundation/avplayeritemintegratedtimelinesnapshot
url: https://developer.apple.com/documentation/avfoundation/avplayeritemintegratedtimelinesnapshot
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AVPlayerItemIntegratedTimelineSnapshot

*Class*

An immutable representation of inspectable details of an integrated timeline object.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
class AVPlayerItemIntegratedTimelineSnapshot
```

## Overview

A snapshot doesn’t reflect the new timeline state as playback progresses. You can request a new snapshot instance from an [`AVPlayerItemIntegratedTimeline`](avplayeritemintegratedtimeline.md) that reflect the latest timeline state.

## Topics

### Inspecting the snapshot

- [`duration`](avplayeritemintegratedtimelinesnapshot/duration.md) — The total duration of the primary item and scheduled interstitial events.
- [`currentSegment`](avplayeritemintegratedtimelinesnapshot/currentsegment.md) — The currently playing segment.
- [`segments`](avplayeritemintegratedtimelinesnapshot/segments.md) — The segments for this snapshot.
- [`AVPlayerItemSegment`](avplayeritemsegment.md) — An immutable object that represents a segment of time on the integrated timeline.
- [`currentTime`](avplayeritemintegratedtimelinesnapshot/currenttime.md) — The current time on the integrated timeline when the system created the snapshot.
- [`currentDate`](avplayeritemintegratedtimelinesnapshot/currentdate.md) — The current date on the integrated timeline when the system created the snapshot.

### Time mapping

- [`segmentAndOffsetIntoSegment(forTimelineTime:)`](avplayeritemintegratedtimelinesnapshot/segmentandoffsetintosegment(fortimelinetime_)~a690bd.md)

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

### Inspecting snapshots

- [`currentSnapshot`](avplayeritemintegratedtimeline/currentsnapshot.md) — An immutable representation of the timeline state at time of request.
- [`snapshotsOutOfSyncNotification`](avplayeritemintegratedtimeline/snapshotsoutofsyncnotification.md) — A notification the system posts when the snapshot objects provided by this timeline become out of sync with the current timeline state.
