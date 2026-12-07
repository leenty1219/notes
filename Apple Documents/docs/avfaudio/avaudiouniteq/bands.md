---
title: "bands"
path: /documentation/avfaudio/avaudiouniteq/bands
url: https://developer.apple.com/documentation/avfaudio/avaudiouniteq/bands
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# bands

*Instance Property*

An array of equalizer filter parameters.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var bands: [AVAudioUnitEQFilterParameters] { get }
```

## Discussion

The number of elements in the array is equal to the number of bands.

## See Also

### Configuring equalizer bands

- [`AVAudioUnitEQFilterParameters`](../avaudiouniteqfilterparameters.md) — An object that encapsulates the parameters that the equalizer uses.
- [`globalGain`](globalgain.md) — The overall gain adjustment that the audio unit applies to the signal, in decibels.
