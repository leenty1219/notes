---
title: "level"
path: /documentation/avfaudio/avaudioenvironmentreverbparameters/level
url: https://developer.apple.com/documentation/avfaudio/avaudioenvironmentreverbparameters/level
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# level

*Instance Property*

Controls the amount of reverb, in decibels.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var level: Float { get set }
```

## Discussion

The default value is `0.0`. The values must be within the range of `-40` to `40` dB.

## See Also

### Getting and setting reverb values

- [`filterParameters`](filterparameters.md) — A filter that the system applies to the output.
- [`loadFactoryReverbPreset(_:)`](loadfactoryreverbpreset(__)~e229fa.md) — Loads one of the reverbs factory presets.
