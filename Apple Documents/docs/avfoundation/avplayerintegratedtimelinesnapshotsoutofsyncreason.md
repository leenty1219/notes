---
title: "AVPlayerIntegratedTimelineSnapshotsOutOfSyncReason"
path: /documentation/avfoundation/avplayerintegratedtimelinesnapshotsoutofsyncreason
url: https://developer.apple.com/documentation/avfoundation/avplayerintegratedtimelinesnapshotsoutofsyncreason
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVPlayerIntegratedTimelineSnapshotsOutOfSyncReason

*Structure*

Constants that represent the reason for an out-of-sync state.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVPlayerIntegratedTimelineSnapshotsOutOfSyncReason
```

## Topics

### Getting the reasons

- [`segmentsChanged`](avplayerintegratedtimelinesnapshotsoutofsyncreason/segmentschanged.md) — The snapshot is out of sync due to a change of segments.
- [`currentSegmentChanged`](avplayerintegratedtimelinesnapshotsoutofsyncreason/currentsegmentchanged.md) — The snapshot is out of sync due to a change of the current segment.
- [`loadedTimeRangesChanged`](avplayerintegratedtimelinesnapshotsoutofsyncreason/loadedtimerangeschanged.md) — The snapshot is out of sync due to a change of the loaded time ranges.

### Creating a reason

- [`init(rawValue:)`](avplayerintegratedtimelinesnapshotsoutofsyncreason/init(rawvalue_)~856649.md) — Creates a new out-of-sync reason from the value you specify.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### User-information keys

- [`snapshotsOutOfSyncReasonKey`](avplayeritemintegratedtimeline/snapshotsoutofsyncreasonkey.md) — A key to retrieve the reason for an out-of-sync state notification.
