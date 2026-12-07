---
title: "AVAudioSessionRouteDescription"
path: /documentation/avfaudio/avaudiosessionroutedescription
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionroutedescription
kind: class
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioSessionRouteDescription

*Class*

An object that describes the input and output ports associated with a session’s audio route.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioSessionRouteDescription
```

## Mentioned in

- [Responding to audio route changes](responding-to-audio-route-changes.md)

## Overview

You don’t create instances of this class yourself. Instead, you retrieve the current audio route from your app’s [`AVAudioSession`](avaudiosession.md) object.

## Topics

### Getting the route’s ports

- [`inputs`](avaudiosessionroutedescription/inputs.md) — An array of audio input port descriptions.
- [`outputs`](avaudiosessionroutedescription/outputs.md) — An array of audio output port descriptions.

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

### Inspecting the current route

- [`currentRoute`](avaudiosession/currentroute.md) — A description of the current audio route’s input and output ports.
- [`AVAudioSessionPortDescription`](avaudiosessionportdescription.md) — Information about the capabilities of the port and the hardware channels it supports.
- [`routeChangeNotification`](avaudiosession/routechangenotification.md) — A notification the system posts when its audio route changes.
