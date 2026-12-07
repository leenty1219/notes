---
title: "setParticipantLimit(_:forWaitingOutSuspensionsWithReason:)"
path: /documentation/avfoundation/avplaybackcoordinator/setparticipantlimit(_:forwaitingoutsuspensionswithreason:)
url: https://developer.apple.com/documentation/avfoundation/avplaybackcoordinator/setparticipantlimit(_:forwaitingoutsuspensionswithreason:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# setParticipantLimit(_:forWaitingOutSuspensionsWithReason:)

*Instance Method*

Sets a limit on the number of partipants that a group may contain before the coordinator stops waiting on suspensions that occur for a particular reason.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
func setParticipantLimit(_ participantLimit: Int, forWaitingOutSuspensionsWithReason reason: AVCoordinatedPlaybackSuspension.Reason)
```

## Parameters

- `participantLimit`: The number of participants.
- `reason`: The suspension reason to set a limit for.

## Discussion

This method provides additional configuration of the values your app sets for the [`suspensionReasonsThatTriggerWaiting`](suspensionreasonsthattriggerwaiting.md) property. When a coordinator decides whether one participant’s suspensions cause others to wait, it also considers any participant limits that you set on the group.

## See Also

### Configuring playback policies

- [`participantLimitForWaitingOutSuspensions(withReason:)`](participantlimitforwaitingoutsuspensions(withreason_)~ce980d.md) — Returns the limit on the number of partipants that a group may contain before the coordinator stops waiting on suspensions that occur for a particular reason.
- [`suspensionReasonsThatTriggerWaiting`](suspensionreasonsthattriggerwaiting.md) — The reasons that cause a coordinator to suspend playback.
- [`pauseSnapsToMediaTimeOfOriginator`](pausesnapstomediatimeoforiginator.md) — A Boolean value that indicates whether participants mirror the originator’s stop time when they pause.
