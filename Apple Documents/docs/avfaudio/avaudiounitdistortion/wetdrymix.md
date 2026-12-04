---
title: "wetDryMix"
path: /documentation/avfaudio/avaudiounitdistortion/wetdrymix
url: https://developer.apple.com/documentation/avfaudio/avaudiounitdistortion/wetdrymix
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# wetDryMix

*Instance Property*

The blend of the distorted and dry signals.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var wetDryMix: Float { get set }
```

## Discussion

You specify the blend as a percentage. The default value is `50%`. The valid range is `0%` through `100%`, where `0` represents all dry.

## See Also

### Adjusting gain and mix

- [`preGain`](pregain.md) — The gain that the audio unit applies to the signal before distortion, in decibels.
