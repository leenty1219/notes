---
title: "AVPlaybackCoordinator"
path: /documentation/avfoundation/avplaybackcoordinator
url: https://developer.apple.com/documentation/avfoundation/avplaybackcoordinator
kind: class
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# AVPlaybackCoordinator

*Class*

An object that coordinates the playback of players in a connected group.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
class AVPlaybackCoordinator
```

## Overview

The framework provides two playback coordinator subclasses that manage different types of player objects:

- [`AVPlayerPlaybackCoordinator`](avplayerplaybackcoordinator.md) coordinates the state of [`AVPlayer`](avplayer.md) objects. If your app uses [`AVPlayer`](avplayer.md), continue to use its standard interfaces to control playback. The coordinator intercepts changes to the player’s rate and time, and propagates them to other players in the group.
- [`AVDelegatingPlaybackCoordinator`](avdelegatingplaybackcoordinator.md) coordinates the state of custom player objects. If your app uses a custom player, such as one that renders media using [`AVSampleBufferDisplayLayer`](avsamplebufferdisplaylayer.md) and [`AVSampleBufferAudioRenderer`](avsamplebufferaudiorenderer.md), use this object to coordinate group playback. Adopt the coordinator’s delegate protocol so that your player responds to the commands that the coordinator issues.

> **Note**
>
>  Use the [`Group Activities`](../groupactivities.md) framework to connect a playback coordinator to its peers.

## Topics

### Configuring playback policies

- [`participantLimitForWaitingOutSuspensions(withReason:)`](avplaybackcoordinator/participantlimitforwaitingoutsuspensions(withreason_)~ce980d.md) — Returns the limit on the number of partipants that a group may contain before the coordinator stops waiting on suspensions that occur for a particular reason.
- [`setParticipantLimit(_:forWaitingOutSuspensionsWithReason:)`](avplaybackcoordinator/setparticipantlimit(__forwaitingoutsuspensionswithreason_)~cc9bf5.md) — Sets a limit on the number of partipants that a group may contain before the coordinator stops waiting on suspensions that occur for a particular reason.
- [`suspensionReasonsThatTriggerWaiting`](avplaybackcoordinator/suspensionreasonsthattriggerwaiting.md) — The reasons that cause a coordinator to suspend playback.
- [`pauseSnapsToMediaTimeOfOriginator`](avplaybackcoordinator/pausesnapstomediatimeoforiginator.md) — A Boolean value that indicates whether participants mirror the originator’s stop time when they pause.

### Suspending state coordination

- [`beginSuspension(for:)`](avplaybackcoordinator/beginsuspension(for_)~586835.md) — Tells the coordinator to stop sending playback commands temporarily when the playback object disconnects from the group activity.
- [`AVCoordinatedPlaybackSuspension`](avcoordinatedplaybacksuspension.md) — An object that represents a temporary suspension of coordinated playback.
- [`expectedItemTime(atHostTime:)`](avplaybackcoordinator/expecteditemtime(athosttime_)~0730c9.md) — Returns a time in the current item’s timeline that the coordinator expects to play at the specified host time.

### Observing suspension reasons

- [`suspensionReasons`](avplaybackcoordinator/suspensionreasons.md) — The reasons a coordinator is currently unable to participate in a group playback activity.
- [`suspensionReasonsDidChangeNotification`](avplaybackcoordinator/suspensionreasonsdidchangenotification.md) — A notification that the coordinator posts when its suspension reasons change.

### Observing other participants

- [`otherParticipants`](avplaybackcoordinator/otherparticipants.md) — The identifiers of the other participants in a group.
- [`AVCoordinatedPlaybackParticipant`](avcoordinatedplaybackparticipant.md) — An object that represents a participant in a coordinated playback session.
- [`otherParticipantsDidChangeNotification`](avplaybackcoordinator/otherparticipantsdidchangenotification.md) — A notification that the coordinator posts when its other participants change.

### Coordinating with group sessions

- [`coordinateWithSession(_:)`](avplaybackcoordinator/coordinatewithsession(__)~805718.md) — Begins coordination of a player with a group session.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVDelegatingPlaybackCoordinator`](avdelegatingplaybackcoordinator.md) — A playback coordinator subclass that coordinates the playback of custom player objects in a connected group.
- [`AVPlayerPlaybackCoordinator`](avplayerplaybackcoordinator.md) — A playback coordinator subclass that coordinates the playback of player objects in a connected group.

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

### SharePlay

- [Destination Video](../visionos/destination-video.md) — Leverage SwiftUI to build an immersive media experience in a multiplatform app.
- [Supporting coordinated media playback](supporting-coordinated-media-playback.md) — Create synchronized media experiences that enable users to watch and listen across devices.
- [`AVPlayerPlaybackCoordinator`](avplayerplaybackcoordinator.md) — A playback coordinator subclass that coordinates the playback of player objects in a connected group.
- [`AVDelegatingPlaybackCoordinator`](avdelegatingplaybackcoordinator.md) — A playback coordinator subclass that coordinates the playback of custom player objects in a connected group.
- [`AVPlaybackCoordinationMedium`](avplaybackcoordinationmedium.md) — The AVPlaybackCoordinationMedium passes states and messages between its connected playback coordinators.
