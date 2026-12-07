---
title: "AVAudioSessionPortDescription"
path: /documentation/avfaudio/avaudiosessionportdescription
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionportdescription
kind: class
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioSessionPortDescription

*Class*

Information about the capabilities of the port and the hardware channels it supports.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioSessionPortDescription
```

## Overview

A port description object describes a single input or output port associated with an audio route. Examples of audio ports include a device’s built-in speaker, a microphone on a wired headset, and a Bluetooth device supporting the Advanced Audio Distribution Profile (A2DP).

You can query the audio session’s [`currentRoute`](avaudiosession/currentroute.md) property to get information about the active set of input and output ports. To change the current audio routing, call the [`setPreferredInput(_:)`](avaudiosession/setpreferredinput(__)~d174e0.md) method. For example, on a device with a wired headset attached, the audio session’s [`availableInputs`](avaudiosession/availableinputs.md) array may contain two port descriptions: one for the headset microphone and one for the device’s built-in microphone. You can use the audio session’s [`setPreferredInput(_:)`](avaudiosession/setpreferredinput(__)~d174e0.md) method to select the headset or built-in microphone for audio input.

## Topics

### Getting the port attributes

- [`portName`](avaudiosessionportdescription/portname.md) — A descriptive name for the port.
- [`portType`](avaudiosessionportdescription/porttype.md) — The type of the port.
- [`AVAudioSession.Port`](avaudiosession/port.md) — A structure that defines the available input and output port types.
- [`channels`](avaudiosessionportdescription/channels.md) — An array of channel objects that describe the port’s input or output channels.
- [`AVAudioSessionChannelDescription`](avaudiosessionchanneldescription.md) — A class that describes a hardware channel on the current device.
- [`uid`](avaudiosessionportdescription/uid.md) — A system-assigned unique identifier (UID) for the port.
- [`hasHardwareVoiceCallProcessing`](avaudiosessionportdescription/hashardwarevoicecallprocessing.md) — A Boolean value that indicates whether the associated hardware port has built-in processing for two-way voice communication.
- [`isSpatialAudioEnabled`](avaudiosessionportdescription/isspatialaudioenabled.md) — A Boolean value that indicates whether the port supports spatial audio playback.

### Managing a port’s data sources

- [`dataSources`](avaudiosessionportdescription/datasources.md) — The available data sources for the port.
- [`selectedDataSource`](avaudiosessionportdescription/selecteddatasource.md) — The currently selected audio data source for the port.
- [`preferredDataSource`](avaudiosessionportdescription/preferreddatasource.md) — The preferred audio data source for the port.
- [`setPreferredDataSource(_:)`](avaudiosessionportdescription/setpreferreddatasource(__)~1f11fb.md) — Sets the preferred audio data source for the port.

### Accessing the port extension

- [`bluetoothMicrophoneExtension`](avaudiosessionportdescription/bluetoothmicrophoneextension.md) — An optional port extension that describes capabilities relevant to Bluetooth microphone ports.
- [`AVAudioSessionPortExtensionBluetoothMicrophone`](avaudiosessionportextensionbluetoothmicrophone.md) — An object that describes capabilities of Bluetooth microphone ports.
- [`AVAudioSessionCapability`](avaudiosessioncapability.md) — Describes whether a specific capability is supported and if that capability is currently enabled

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
- [`AVAudioSessionRouteDescription`](avaudiosessionroutedescription.md) — An object that describes the input and output ports associated with a session’s audio route.
- [`routeChangeNotification`](avaudiosession/routechangenotification.md) — A notification the system posts when its audio route changes.
