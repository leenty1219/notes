---
title: "reapplyCurrentItemStateToPlaybackControlDelegate()"
path: /documentation/avfoundation/avdelegatingplaybackcoordinator/reapplycurrentitemstatetoplaybackcontroldelegate()
url: https://developer.apple.com/documentation/avfoundation/avdelegatingplaybackcoordinator/reapplycurrentitemstatetoplaybackcontroldelegate()
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# reapplyCurrentItemStateToPlaybackControlDelegate()

*Instance Method*

Tells the coordinator to reissue current play state commands to synchronize the current item to the state of other participants.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
func reapplyCurrentItemStateToPlaybackControlDelegate()
```

## See Also

### Coordinating state changes

- [`coordinateRateChange(to:options:)`](coordinateratechange(to_options_)~e8cfa2.md) — Coordinates a rate change across all participants, waiting for others to become ready, if necessary.
- [`coordinateSeek(to:options:)`](coordinateseek(to_options_)~815a07.md) — Coordinates a seek to the specified time for all connected participants.
- [`transitionToItem(withIdentifier:proposingInitialTimingBasedOn:)`](transitiontoitem(withidentifier_proposinginitialtimingbasedon_)~e945ca.md) — Tells the coordinator to transition to a new item.
- [`AVDelegatingPlaybackCoordinatorSeekOptions`](../avdelegatingplaybackcoordinatorseekoptions.md) — Constants that define seek options.
- [`AVDelegatingPlaybackCoordinatorRateChangeOptions`](../avdelegatingplaybackcoordinatorratechangeoptions.md) — Constants that define rate change options.
