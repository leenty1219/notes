---
title: "loadFactoryReverbPreset(_:)"
path: /documentation/avfaudio/avaudioenvironmentreverbparameters/loadfactoryreverbpreset(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudioenvironmentreverbparameters/loadfactoryreverbpreset(_:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# loadFactoryReverbPreset(_:)

*Instance Method*

Loads one of the reverbs factory presets.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func loadFactoryReverbPreset(_ preset: AVAudioUnitReverbPreset)
```

## Parameters

- `preset`: A reverb preset to load.

## Discussion

Loading a factory reverb preset changes the sound of the reverb. This is independent of the filter which follows the reverb in the signal chain.

## See Also

### Related Documentation

- [`enable`](enable.md) — A Boolean value that indicates whether reverberation is in an enabled state.

### Getting and setting reverb values

- [`level`](level.md) — Controls the amount of reverb, in decibels.
- [`filterParameters`](filterparameters.md) — A filter that the system applies to the output.
