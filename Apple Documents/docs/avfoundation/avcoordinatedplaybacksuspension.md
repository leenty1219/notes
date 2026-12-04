---
title: "AVCoordinatedPlaybackSuspension"
path: /documentation/avfoundation/avcoordinatedplaybacksuspension
url: https://developer.apple.com/documentation/avfoundation/avcoordinatedplaybacksuspension
kind: class
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# AVCoordinatedPlaybackSuspension

*Class*

An object that represents a temporary suspension of coordinated playback.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
class AVCoordinatedPlaybackSuspension
```

## Overview

See the playback coordinator’s [`beginSuspension(for:)`](avplaybackcoordinator/beginsuspension(for_)~586835.md) method for details about suspending playback.

## Topics

### Inspecting a suspension

- [`beginDate`](avcoordinatedplaybacksuspension/begindate.md) — The time the suspension begins.
- [`reason`](avcoordinatedplaybacksuspension/reason-swift.property.md) — The reason for the suspension.
- [`AVCoordinatedPlaybackSuspension.Reason`](avcoordinatedplaybacksuspension/reason-swift.struct.md) — Constants that identify playback suspension reasons.

### Ending a suspension

- [`end()`](avcoordinatedplaybacksuspension/end().md) — Ends a suspension.
- [`end(proposingNewTime:)`](avcoordinatedplaybacksuspension/end(proposingnewtime_)~6cc22c.md) — Ends a suspension and proposes a new playback time to the group.

### Initializers

- [`init(_:)`](avcoordinatedplaybacksuspension/reason-swift.struct/init(__)~00a2b9.md) — Creates a suspension with a string.
- [`init(rawValue:)`](avcoordinatedplaybacksuspension/reason-swift.struct/init(rawvalue_)~856649.md) — Creates a suspension with a raw string value.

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

### Suspending state coordination

- [`beginSuspension(for:)`](avplaybackcoordinator/beginsuspension(for_)~586835.md) — Tells the coordinator to stop sending playback commands temporarily when the playback object disconnects from the group activity.
- [`expectedItemTime(atHostTime:)`](avplaybackcoordinator/expecteditemtime(athosttime_)~0730c9.md) — Returns a time in the current item’s timeline that the coordinator expects to play at the specified host time.
