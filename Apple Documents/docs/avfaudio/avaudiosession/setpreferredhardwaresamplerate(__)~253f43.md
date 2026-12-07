---
title: "setPreferredHardwareSampleRate(_:)"
path: /documentation/avfaudio/avaudiosession/setpreferredhardwaresamplerate(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setpreferredhardwaresamplerate(_:)
kind: method
module: AVFAudio
platforms: "Mac Catalyst 14.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)"
---

# setPreferredHardwareSampleRate(_:)

*Instance Method*

Sets the preferred hardware sample rate for input and output.

**Availability:** Mac Catalyst 14.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)

```swift
func setPreferredHardwareSampleRate(_ sampleRate: Double) throws
```

## Parameters

- `sampleRate`: The hardware sample rate you want to use. The available range for hardware sample rate is device dependent.

## See Also

### Inspecting audio hardware

- [`currentHardwareInputNumberOfChannels`](currenthardwareinputnumberofchannels.md) — The number of audio hardware input channels. *(deprecated)*
- [`currentHardwareOutputNumberOfChannels`](currenthardwareoutputnumberofchannels.md) — The number of audio hardware output channels. *(deprecated)*
- [`currentHardwareSampleRate`](currenthardwaresamplerate.md) — The audio hardware sample rate, in hertz. *(deprecated)*
- [`inputIsAvailable`](inputisavailable.md) — A Boolean value that indicates whether a hardware audio input path is available. *(deprecated)*
- [`preferredHardwareSampleRate`](preferredhardwaresamplerate.md) — The preferred hardware sample rate, in hertz. *(deprecated)*
