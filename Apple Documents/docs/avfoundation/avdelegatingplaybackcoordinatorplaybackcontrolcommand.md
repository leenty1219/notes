---
title: "AVDelegatingPlaybackCoordinatorPlaybackControlCommand"
path: /documentation/avfoundation/avdelegatingplaybackcoordinatorplaybackcontrolcommand
url: https://developer.apple.com/documentation/avfoundation/avdelegatingplaybackcoordinatorplaybackcontrolcommand
kind: class
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# AVDelegatingPlaybackCoordinatorPlaybackControlCommand

*Class*

An abstract superclass for playback commands.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
class AVDelegatingPlaybackCoordinatorPlaybackControlCommand
```

## Overview

Playback commands inherit state that identifies their originator and applicable item.

## Topics

### Accessing command details

- [`expectedCurrentItemIdentifier`](avdelegatingplaybackcoordinatorplaybackcontrolcommand/expectedcurrentitemidentifier.md) — An item identifier the coordinator issues the command for.
- [`originator`](avdelegatingplaybackcoordinatorplaybackcontrolcommand/originator.md) — The participant that causes the coordinator to issue the command.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVDelegatingPlaybackCoordinatorBufferingCommand`](avdelegatingplaybackcoordinatorbufferingcommand.md) — A command that indicates to start buffering data in preparation for playback.
- [`AVDelegatingPlaybackCoordinatorPauseCommand`](avdelegatingplaybackcoordinatorpausecommand.md) — A command that indicates to pause playback.
- [`AVDelegatingPlaybackCoordinatorPlayCommand`](avdelegatingplaybackcoordinatorplaycommand.md) — A command that indicates to play at a specific rate and time.
- [`AVDelegatingPlaybackCoordinatorSeekCommand`](avdelegatingplaybackcoordinatorseekcommand.md) — A command that indicates to seek to a new time in the item timeline.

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

### Playback commands

- [`AVDelegatingPlaybackCoordinatorPlayCommand`](avdelegatingplaybackcoordinatorplaycommand.md) — A command that indicates to play at a specific rate and time.
- [`AVDelegatingPlaybackCoordinatorPauseCommand`](avdelegatingplaybackcoordinatorpausecommand.md) — A command that indicates to pause playback.
- [`AVDelegatingPlaybackCoordinatorSeekCommand`](avdelegatingplaybackcoordinatorseekcommand.md) — A command that indicates to seek to a new time in the item timeline.
- [`AVDelegatingPlaybackCoordinatorBufferingCommand`](avdelegatingplaybackcoordinatorbufferingcommand.md) — A command that indicates to start buffering data in preparation for playback.
