---
title: "AVAudioSession.Port"
path: /documentation/avfaudio/avaudiosession/port
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/port
kind: struct
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.Port

*Structure*

A structure that defines the available input and output port types.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
struct Port
```

## Topics

### Creating a port

- [`init(rawValue:)`](port/init(rawvalue_)~856649.md) — Creates a new instance with the raw value you specify.

### Getting input ports

- [`builtInMic`](port/builtinmic.md) — An input from a device’s built-in microphone.
- [`continuityMicrophone`](port/continuitymicrophone.md) — An input from a Continuity Microphone on Apple TV.
- [`headsetMic`](port/headsetmic.md) — An input from a wired headset’s built-in microphone.
- [`lineIn`](port/linein.md) — A line-level input from the dock connector.

### Getting output ports

- [`airPlay`](port/airplay.md) — An output to an AirPlay device.
- [`bluetoothA2DP`](port/bluetootha2dp.md) — An output to a Bluetooth A2DP device.
- [`bluetoothLE`](port/bluetoothle.md) — An output to a Bluetooth Low Energy (LE) device.
- [`builtInReceiver`](port/builtinreceiver.md) — An output to the speaker you hold to your ear when you’re on a phone call.
- [`builtInSpeaker`](port/builtinspeaker.md) — An output to the device’s built-in speaker.
- [`HDMI`](port/hdmi.md) — An output to a High-Definition Multimedia Interface (HDMI) device.
- [`headphones`](port/headphones.md) — An output to wired headphones.
- [`lineOut`](port/lineout.md) — A line-level output to the dock connector.
- [`mediaDeviceExtension`](port/mediadeviceextension.md) — Output to a media device vended through a system-wide extension that the user has installed

### Getting I/O ports

- [`AVB`](port/avb.md) — An I/O connection to an Audio Video Bridging (AVB) device.
- [`PCI`](port/pci.md) — An I/O connection to a Peripheral Component Interconnect (PCI) device.
- [`bluetoothHFP`](port/bluetoothhfp.md) — An I/O connection to a Bluetooth Hands-Free Profile device.
- [`carAudio`](port/caraudio.md) — An I/O connection through Car Audio.
- [`displayPort`](port/displayport.md) — An I/O connection to a DisplayPort device.
- [`fireWire`](port/firewire.md) — An I/O connection to a FireWire device.
- [`mediaDeviceExtension`](port/mediadeviceextension.md) — Output to a media device vended through a system-wide extension that the user has installed
- [`thunderbolt`](port/thunderbolt.md) — An I/O connection to a Thunderbolt device.
- [`usbAudio`](port/usbaudio.md) — An I/O connection to a Universal Serial Bus (USB) device.
- [`virtual`](port/virtual.md) — An I/O connection that doesn’t correspond to physical audio hardware.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the port attributes

- [`portName`](../avaudiosessionportdescription/portname.md) — A descriptive name for the port.
- [`portType`](../avaudiosessionportdescription/porttype.md) — The type of the port.
- [`channels`](../avaudiosessionportdescription/channels.md) — An array of channel objects that describe the port’s input or output channels.
- [`AVAudioSessionChannelDescription`](../avaudiosessionchanneldescription.md) — A class that describes a hardware channel on the current device.
- [`uid`](../avaudiosessionportdescription/uid.md) — A system-assigned unique identifier (UID) for the port.
- [`hasHardwareVoiceCallProcessing`](../avaudiosessionportdescription/hashardwarevoicecallprocessing.md) — A Boolean value that indicates whether the associated hardware port has built-in processing for two-way voice communication.
- [`isSpatialAudioEnabled`](../avaudiosessionportdescription/isspatialaudioenabled.md) — A Boolean value that indicates whether the port supports spatial audio playback.
