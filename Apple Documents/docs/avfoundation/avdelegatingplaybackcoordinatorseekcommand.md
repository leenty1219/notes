---
title: "AVDelegatingPlaybackCoordinatorSeekCommand"
path: /documentation/avfoundation/avdelegatingplaybackcoordinatorseekcommand
url: https://developer.apple.com/documentation/avfoundation/avdelegatingplaybackcoordinatorseekcommand
kind: class
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# AVDelegatingPlaybackCoordinatorSeekCommand

*Class*

A command that indicates to seek to a new time in the item timeline.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
class AVDelegatingPlaybackCoordinatorSeekCommand
```

## Topics

### Accessing command details

- [`shouldBufferInAnticipationOfPlayback`](avdelegatingplaybackcoordinatorseekcommand/shouldbufferinanticipationofplayback.md) — A Boolean value that indicates whether the player starts buffering in anticipation of a request to begin playback.
- [`anticipatedPlaybackRate`](avdelegatingplaybackcoordinatorseekcommand/anticipatedplaybackrate.md) — The rate at which the coordinator expects playback to resume.
- [`itemTime`](avdelegatingplaybackcoordinatorseekcommand/itemtime.md) — The time to seek to in the item timeline.
- [`completionDueDate`](avdelegatingplaybackcoordinatorseekcommand/completionduedate.md) — The deadline by which the coordinator expects the delegate to handle the command.

## Relationships

### Inherits From

- [`AVDelegatingPlaybackCoordinatorPlaybackControlCommand`](avdelegatingplaybackcoordinatorplaybackcontrolcommand.md) — An abstract superclass for playback commands.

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

- [`AVDelegatingPlaybackCoordinatorPlaybackControlCommand`](avdelegatingplaybackcoordinatorplaybackcontrolcommand.md) — An abstract superclass for playback commands.
- [`AVDelegatingPlaybackCoordinatorPlayCommand`](avdelegatingplaybackcoordinatorplaycommand.md) — A command that indicates to play at a specific rate and time.
- [`AVDelegatingPlaybackCoordinatorPauseCommand`](avdelegatingplaybackcoordinatorpausecommand.md) — A command that indicates to pause playback.
- [`AVDelegatingPlaybackCoordinatorBufferingCommand`](avdelegatingplaybackcoordinatorbufferingcommand.md) — A command that indicates to start buffering data in preparation for playback.
