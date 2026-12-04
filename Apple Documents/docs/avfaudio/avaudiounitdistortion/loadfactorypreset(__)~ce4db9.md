---
title: "loadFactoryPreset(_:)"
path: /documentation/avfaudio/avaudiounitdistortion/loadfactorypreset(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiounitdistortion/loadfactorypreset(_:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# loadFactoryPreset(_:)

*Instance Method*

Configures the audio distortion unit by loading a distortion preset.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
func loadFactoryPreset(_ preset: AVAudioUnitDistortionPreset)
```

## Parameters

- `preset`: The distortion preset.

## Discussion

For more information about possible values for `preset`, see [`AVAudioUnitDistortionPreset`](../avaudiounitdistortionpreset.md). The default value is [`AVAudioUnitDistortionPreset.drumsBitBrush`](../avaudiounitdistortionpreset/drumsbitbrush.md).

## See Also

### Configuring the distortion

- [`AVAudioUnitDistortionPreset`](../avaudiounitdistortionpreset.md) — Constants that represent preset audio distortions.
