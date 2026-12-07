---
title: "currentHardwareSampleRate"
path: /documentation/avfaudio/avaudiosession/currenthardwaresamplerate
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/currenthardwaresamplerate
kind: property
module: AVFAudio
platforms: "Mac Catalyst 14.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)"
---

# currentHardwareSampleRate

*Instance Property*

The audio hardware sample rate, in hertz.

**Availability:** Mac Catalyst 14.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)

```swift
var currentHardwareSampleRate: Double { get }
```

## Discussion

Obtain the value of this property after activating your audio session. After successful activation, the value of this property doesn’t change while your session remains active.

## See Also

### Inspecting audio hardware

- [`currentHardwareInputNumberOfChannels`](currenthardwareinputnumberofchannels.md) — The number of audio hardware input channels. *(deprecated)*
- [`currentHardwareOutputNumberOfChannels`](currenthardwareoutputnumberofchannels.md) — The number of audio hardware output channels. *(deprecated)*
- [`inputIsAvailable`](inputisavailable.md) — A Boolean value that indicates whether a hardware audio input path is available. *(deprecated)*
- [`preferredHardwareSampleRate`](preferredhardwaresamplerate.md) — The preferred hardware sample rate, in hertz. *(deprecated)*
- [`setPreferredHardwareSampleRate(_:)`](setpreferredhardwaresamplerate(__)~253f43.md) — Sets the preferred hardware sample rate for input and output. *(deprecated)*
