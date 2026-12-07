---
title: "portType"
path: /documentation/avfaudio/avaudiosessionportdescription/porttype
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionportdescription/porttype
kind: property
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# portType

*Instance Property*

The type of the port.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var portType: AVAudioSession.Port { get }
```

## Discussion

The value of this property can be any of the constants declared in `Input Ports`, `Output Port Types`, or `I/O Port Types`.

## See Also

### Getting the port attributes

- [`portName`](portname.md) — A descriptive name for the port.
- [`AVAudioSession.Port`](../avaudiosession/port.md) — A structure that defines the available input and output port types.
- [`channels`](channels.md) — An array of channel objects that describe the port’s input or output channels.
- [`AVAudioSessionChannelDescription`](../avaudiosessionchanneldescription.md) — A class that describes a hardware channel on the current device.
- [`uid`](uid.md) — A system-assigned unique identifier (UID) for the port.
- [`hasHardwareVoiceCallProcessing`](hashardwarevoicecallprocessing.md) — A Boolean value that indicates whether the associated hardware port has built-in processing for two-way voice communication.
- [`isSpatialAudioEnabled`](isspatialaudioenabled.md) — A Boolean value that indicates whether the port supports spatial audio playback.
