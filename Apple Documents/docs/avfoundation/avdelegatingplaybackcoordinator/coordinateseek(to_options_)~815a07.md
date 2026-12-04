---
title: "coordinateSeek(to:options:)"
path: /documentation/avfoundation/avdelegatingplaybackcoordinator/coordinateseek(to:options:)
url: https://developer.apple.com/documentation/avfoundation/avdelegatingplaybackcoordinator/coordinateseek(to:options:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# coordinateSeek(to:options:)

*Instance Method*

Coordinates a seek to the specified time for all connected participants.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
func coordinateSeek(to time: CMTime, options: AVDelegatingPlaybackCoordinatorSeekOptions = [])
```

## Parameters

- `time`: A time the group seeks to when the command ends.
- `options`: Additional configuration of the seek.

## Discussion

To end a suspension and also affect the group timing, see [`end(proposingNewTime:)`](../avcoordinatedplaybacksuspension/end(proposingnewtime_)~6cc22c.md).

> **Note**
>
>  Calling this method while the coordinator is in a suspended state affects only the local playback object. It doesn’t affect group state, even after the suspension ends.

## See Also

### Coordinating state changes

- [`coordinateRateChange(to:options:)`](coordinateratechange(to_options_)~e8cfa2.md) — Coordinates a rate change across all participants, waiting for others to become ready, if necessary.
- [`transitionToItem(withIdentifier:proposingInitialTimingBasedOn:)`](transitiontoitem(withidentifier_proposinginitialtimingbasedon_)~e945ca.md) — Tells the coordinator to transition to a new item.
- [`reapplyCurrentItemStateToPlaybackControlDelegate()`](reapplycurrentitemstatetoplaybackcontroldelegate().md) — Tells the coordinator to reissue current play state commands to synchronize the current item to the state of other participants.
- [`AVDelegatingPlaybackCoordinatorSeekOptions`](../avdelegatingplaybackcoordinatorseekoptions.md) — Constants that define seek options.
- [`AVDelegatingPlaybackCoordinatorRateChangeOptions`](../avdelegatingplaybackcoordinatorratechangeoptions.md) — Constants that define rate change options.
