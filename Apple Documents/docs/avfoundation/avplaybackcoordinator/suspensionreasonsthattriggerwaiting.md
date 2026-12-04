---
title: "suspensionReasonsThatTriggerWaiting"
path: /documentation/avfoundation/avplaybackcoordinator/suspensionreasonsthattriggerwaiting
url: https://developer.apple.com/documentation/avfoundation/avplaybackcoordinator/suspensionreasonsthattriggerwaiting
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# suspensionReasonsThatTriggerWaiting

*Instance Property*

The reasons that cause a coordinator to suspend playback.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
var suspensionReasonsThatTriggerWaiting: [AVCoordinatedPlaybackSuspension.Reason] { get set }
```

## See Also

### Configuring playback policies

- [`participantLimitForWaitingOutSuspensions(withReason:)`](participantlimitforwaitingoutsuspensions(withreason_)~ce980d.md) — Returns the limit on the number of partipants that a group may contain before the coordinator stops waiting on suspensions that occur for a particular reason.
- [`setParticipantLimit(_:forWaitingOutSuspensionsWithReason:)`](setparticipantlimit(__forwaitingoutsuspensionswithreason_)~cc9bf5.md) — Sets a limit on the number of partipants that a group may contain before the coordinator stops waiting on suspensions that occur for a particular reason.
- [`pauseSnapsToMediaTimeOfOriginator`](pausesnapstomediatimeoforiginator.md) — A Boolean value that indicates whether participants mirror the originator’s stop time when they pause.
