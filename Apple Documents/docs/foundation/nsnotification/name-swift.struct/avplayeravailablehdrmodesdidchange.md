---
title: "AVPlayerAvailableHDRModesDidChange"
path: /documentation/foundation/nsnotification/name-swift.struct/avplayeravailablehdrmodesdidchange
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/avplayeravailablehdrmodesdidchange
kind: property
module: Foundation
platforms: "iOS 11.2+ (deprecated 26.0), iPadOS 11.2+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), tvOS 11.2+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# AVPlayerAvailableHDRModesDidChange

*Type Property*

A notification the system posts when a player’s available HDR modes change.

**Availability:** iOS 11.2+ (deprecated 26.0), iPadOS 11.2+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), tvOS 11.2+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
static let AVPlayerAvailableHDRModesDidChange: NSNotification.Name
```

## Discussion

The value of a player’s [`availableHDRModes`](../../../avfoundation/avplayer/availablehdrmodes.md) may change due to the connection or disconnection of a display, or other change in resources.

## See Also

### AVFoundation

- [`AVAssetChapterMetadataGroupsDidChange`](avassetchaptermetadatagroupsdidchange.md) — A notification the system posts when an asset’s chapter metadata groups change.
- [`AVAssetContainsFragmentsDidChange`](avassetcontainsfragmentsdidchange.md) — A notification the system posts when an asset’s fragments change.
- [`AVAssetDurationDidChange`](avassetdurationdidchange.md) — A notification the system posts when a fragmented asset minder observes a change to a fragmented asset’s duration.
- [`AVAssetMediaSelectionGroupsDidChange`](avassetmediaselectiongroupsdidchange.md) — A notification the system posts when an asset’s media selection groups change.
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
