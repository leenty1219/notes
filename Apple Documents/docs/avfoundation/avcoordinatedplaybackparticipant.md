---
title: "AVCoordinatedPlaybackParticipant"
path: /documentation/avfoundation/avcoordinatedplaybackparticipant
url: https://developer.apple.com/documentation/avfoundation/avcoordinatedplaybackparticipant
kind: class
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# AVCoordinatedPlaybackParticipant

*Class*

An object that represents a participant in a coordinated playback session.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
class AVCoordinatedPlaybackParticipant
```

## Overview

Access the other participants in a session through the playback coordinator’s [`otherParticipants`](avplaybackcoordinator/otherparticipants.md) property to determine their playback readiness and suspension reasons.

## Topics

### Accessing participant status

- [`identifier`](avcoordinatedplaybackparticipant/identifier.md) — A unique identifier for the participant.
- [`isReadyToPlay`](avcoordinatedplaybackparticipant/isreadytoplay.md) — A Boolean value that indicates whether the participant is ready to start coordinated playback.
- [`suspensionReasons`](avcoordinatedplaybackparticipant/suspensionreasons.md) — The reasons a participant isn’t currently participating in coordinated playback.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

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

### Observing other participants

- [`otherParticipants`](avplaybackcoordinator/otherparticipants.md) — The identifiers of the other participants in a group.
- [`otherParticipantsDidChangeNotification`](avplaybackcoordinator/otherparticipantsdidchangenotification.md) — A notification that the coordinator posts when its other participants change.
