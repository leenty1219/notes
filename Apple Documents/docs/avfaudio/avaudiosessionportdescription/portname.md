---
title: "portName"
path: /documentation/avfaudio/avaudiosessionportdescription/portname
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionportdescription/portname
kind: property
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# portName

*Instance Property*

A descriptive name for the port.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var portName: String { get }
```

## See Also

### Getting the port attributes

- [`portType`](porttype.md) — The type of the port.
- [`AVAudioSession.Port`](../avaudiosession/port.md) — A structure that defines the available input and output port types.
- [`channels`](channels.md) — An array of channel objects that describe the port’s input or output channels.
- [`AVAudioSessionChannelDescription`](../avaudiosessionchanneldescription.md) — A class that describes a hardware channel on the current device.
- [`uid`](uid.md) — A system-assigned unique identifier (UID) for the port.
- [`hasHardwareVoiceCallProcessing`](hashardwarevoicecallprocessing.md) — A Boolean value that indicates whether the associated hardware port has built-in processing for two-way voice communication.
- [`isSpatialAudioEnabled`](isspatialaudioenabled.md) — A Boolean value that indicates whether the port supports spatial audio playback.
