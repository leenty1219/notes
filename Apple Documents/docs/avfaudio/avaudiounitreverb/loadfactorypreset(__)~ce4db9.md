---
title: "loadFactoryPreset(_:)"
path: /documentation/avfaudio/avaudiounitreverb/loadfactorypreset(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiounitreverb/loadfactorypreset(_:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# loadFactoryPreset(_:)

*Instance Method*

Configures the audio unit as a reverb preset.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
func loadFactoryPreset(_ preset: AVAudioUnitReverbPreset)
```

## Parameters

- `preset`: The reverb preset.

## Discussion

For more information about possible values, see [`AVAudioUnitReverbPreset`](../avaudiounitreverbpreset.md). The default value is [`AVAudioUnitReverbPreset.mediumHall`](../avaudiounitreverbpreset/mediumhall.md).

## See Also

### Loading a reverb preset

- [`AVAudioUnitReverbPreset`](../avaudiounitreverbpreset.md) — Constants that represent preset reverbs.
