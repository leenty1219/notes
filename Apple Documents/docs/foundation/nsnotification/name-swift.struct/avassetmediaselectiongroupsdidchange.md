---
title: "AVAssetMediaSelectionGroupsDidChange"
path: /documentation/foundation/nsnotification/name-swift.struct/avassetmediaselectiongroupsdidchange
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/avassetmediaselectiongroupsdidchange
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAssetMediaSelectionGroupsDidChange

*Type Property*

A notification the system posts when an asset’s media selection groups change.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let AVAssetMediaSelectionGroupsDidChange: NSNotification.Name
```

## Discussion

The system posts this notification only after the value of an asset’s [`availableMediaCharacteristicsWithMediaSelectionOptions`](../../../avfoundation/avpartialasyncproperty/availablemediacharacteristicswithmediaselectionoptions.md) property reaches a status of [`AVKeyValueStatus.loaded`](../../../avfoundation/avkeyvaluestatus/loaded.md).

## See Also

### AVFoundation

- [`AVAssetChapterMetadataGroupsDidChange`](avassetchaptermetadatagroupsdidchange.md) — A notification the system posts when an asset’s chapter metadata groups change.
- [`AVAssetContainsFragmentsDidChange`](avassetcontainsfragmentsdidchange.md) — A notification the system posts when an asset’s fragments change.
- [`AVAssetDurationDidChange`](avassetdurationdidchange.md) — A notification the system posts when a fragmented asset minder observes a change to a fragmented asset’s duration.
- [`AVAssetTrackSegmentsDidChange`](avassettracksegmentsdidchange.md) — A notification the system posts when a fragmented asset minder observes a change to a fragmented asset track’s segments.
- [`AVAssetTrackTimeRangeDidChange`](avassettracktimerangedidchange.md) — A notification the system posts when a fragmented asset minder observes a change to a fragmented asset track’s time range.
- [`AVAssetTrackTrackAssociationsDidChange`](avassettracktrackassociationsdidchange.md) — A notification the system posts when the track associations for an asset track change.
- [`AVAssetWasDefragmented`](avassetwasdefragmented.md) — A notification the system posts when a fragmented asset minder observes that the system defragments the asset on disk.
- [`subjectAreaDidChangeNotification`](../../../avfoundation/avcapturedevice/subjectareadidchangenotification.md) — A notification the system posts when a capture device detects a substantial change to the video subject area.
- [`wasConnectedNotification`](../../../avfoundation/avcapturedevice/wasconnectednotification.md) — A notification the system posts when a new capture device becomes available.
- [`wasDisconnectedNotification`](../../../avfoundation/avcapturedevice/wasdisconnectednotification.md) — A notification the system posts when an existing device becomes unavailable.
- [`formatDescriptionDidChangeNotification`](../../../avfoundation/avcaptureinput/port/formatdescriptiondidchangenotification.md) — A notification the system posts when the capture input port’s format description changes.
- [`didStartRunningNotification`](../../../avfoundation/avcapturesession/didstartrunningnotification.md) — A notification the system posts when a capture session starts.
- [`didStopRunningNotification`](../../../avfoundation/avcapturesession/didstoprunningnotification.md) — A notification the system posts when a capture session stops.
- [`interruptionEndedNotification`](../../../avfoundation/avcapturesession/interruptionendednotification.md) — A notification the system posts when an interruption to a capture session finishes.
- [`runtimeErrorNotification`](../../../avfoundation/avcapturesession/runtimeerrornotification.md) — A notification the system posts when an error occurs during a capture session.
