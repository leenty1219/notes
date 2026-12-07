---
title: "participantLimitForWaitingOutSuspensions(withReason:)"
path: /documentation/avfoundation/avplaybackcoordinator/participantlimitforwaitingoutsuspensions(withreason:)
url: https://developer.apple.com/documentation/avfoundation/avplaybackcoordinator/participantlimitforwaitingoutsuspensions(withreason:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# participantLimitForWaitingOutSuspensions(withReason:)

*Instance Method*

Returns the limit on the number of partipants that a group may contain before the coordinator stops waiting on suspensions that occur for a particular reason.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
func participantLimitForWaitingOutSuspensions(withReason reason: AVCoordinatedPlaybackSuspension.Reason) -> Int
```

## Parameters

- `reason`: The suspension reason to find a participant limit for.

## Return Value

The participant limit.

## See Also

### Configuring playback policies

- [`setParticipantLimit(_:forWaitingOutSuspensionsWithReason:)`](setparticipantlimit(__forwaitingoutsuspensionswithreason_)~cc9bf5.md) — Sets a limit on the number of partipants that a group may contain before the coordinator stops waiting on suspensions that occur for a particular reason.
- [`suspensionReasonsThatTriggerWaiting`](suspensionreasonsthattriggerwaiting.md) — The reasons that cause a coordinator to suspend playback.
- [`pauseSnapsToMediaTimeOfOriginator`](pausesnapstomediatimeoforiginator.md) — A Boolean value that indicates whether participants mirror the originator’s stop time when they pause.
