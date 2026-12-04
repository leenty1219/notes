---
title: "pauseSnapsToMediaTimeOfOriginator"
path: /documentation/avfoundation/avplaybackcoordinator/pausesnapstomediatimeoforiginator
url: https://developer.apple.com/documentation/avfoundation/avplaybackcoordinator/pausesnapstomediatimeoforiginator
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# pauseSnapsToMediaTimeOfOriginator

*Instance Property*

A Boolean value that indicates whether participants mirror the originator’s stop time when they pause.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
var pauseSnapsToMediaTimeOfOriginator: Bool { get set }
```

## Discussion

If this value is [`true`](../../swift/true.md), all participants seek to the originator’s stop time after they pause. Use this setting if it counteracts network delays that result from communicating the originator’s pause state to the other participants.

If this value is [`false`](../../swift/false.md), it’s acceptable for participants to stop at slightly different times, and a pause doesn’t cause the time of other participants to jump back.

## See Also

### Configuring playback policies

- [`participantLimitForWaitingOutSuspensions(withReason:)`](participantlimitforwaitingoutsuspensions(withreason_)~ce980d.md) — Returns the limit on the number of partipants that a group may contain before the coordinator stops waiting on suspensions that occur for a particular reason.
- [`setParticipantLimit(_:forWaitingOutSuspensionsWithReason:)`](setparticipantlimit(__forwaitingoutsuspensionswithreason_)~cc9bf5.md) — Sets a limit on the number of partipants that a group may contain before the coordinator stops waiting on suspensions that occur for a particular reason.
- [`suspensionReasonsThatTriggerWaiting`](suspensionreasonsthattriggerwaiting.md) — The reasons that cause a coordinator to suspend playback.
