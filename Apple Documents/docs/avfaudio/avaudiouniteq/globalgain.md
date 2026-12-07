---
title: "globalGain"
path: /documentation/avfaudio/avaudiouniteq/globalgain
url: https://developer.apple.com/documentation/avfaudio/avaudiouniteq/globalgain
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# globalGain

*Instance Property*

The overall gain adjustment that the audio unit applies to the signal, in decibels.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var globalGain: Float { get set }
```

## Discussion

The default value is `0 db`. The valid range of values is `-96 db` to `24 db`.

## See Also

### Configuring equalizer bands

- [`AVAudioUnitEQFilterParameters`](../avaudiouniteqfilterparameters.md) — An object that encapsulates the parameters that the equalizer uses.
- [`bands`](bands.md) — An array of equalizer filter parameters.
