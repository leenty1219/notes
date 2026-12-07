---
title: "AVAudioSessionChannelDescription"
path: /documentation/avfaudio/avaudiosessionchanneldescription
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionchanneldescription
kind: class
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioSessionChannelDescription

*Class*

A class that describes a hardware channel on the current device.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioSessionChannelDescription
```

## Mentioned in

- [Routing audio to specific devices in multidevice sessions](routing-audio-to-specific-devices-in-multidevice-sessions.md)

## Topics

### Getting the channel information

- [`channelName`](avaudiosessionchanneldescription/channelname.md) — The descriptive name for the channel.
- [`channelNumber`](avaudiosessionchanneldescription/channelnumber.md) — The index of this channel in its owning port’s array of channels.
- [`owningPortUID`](avaudiosessionchanneldescription/owningportuid.md) — The unique identifier (UID) for this channel’s owning port.
- [`channelLabel`](avaudiosessionchanneldescription/channellabel.md) — A description of the physical location of this channel.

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

### Getting the port attributes

- [`portName`](avaudiosessionportdescription/portname.md) — A descriptive name for the port.
- [`portType`](avaudiosessionportdescription/porttype.md) — The type of the port.
- [`AVAudioSession.Port`](avaudiosession/port.md) — A structure that defines the available input and output port types.
- [`channels`](avaudiosessionportdescription/channels.md) — An array of channel objects that describe the port’s input or output channels.
- [`uid`](avaudiosessionportdescription/uid.md) — A system-assigned unique identifier (UID) for the port.
- [`hasHardwareVoiceCallProcessing`](avaudiosessionportdescription/hashardwarevoicecallprocessing.md) — A Boolean value that indicates whether the associated hardware port has built-in processing for two-way voice communication.
- [`isSpatialAudioEnabled`](avaudiosessionportdescription/isspatialaudioenabled.md) — A Boolean value that indicates whether the port supports spatial audio playback.
