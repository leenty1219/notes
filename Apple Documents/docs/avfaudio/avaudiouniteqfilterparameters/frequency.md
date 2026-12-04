---
title: "frequency"
path: /documentation/avfaudio/avaudiouniteqfilterparameters/frequency
url: https://developer.apple.com/documentation/avfaudio/avaudiouniteqfilterparameters/frequency
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# frequency

*Instance Property*

The frequency of the equalizer filter, in hertz.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var frequency: Float { get set }
```

## Discussion

The valid range of values is `20 Hz` through `(SampleRate/2)`.

## See Also

### Configuring a filter band

- [`bandwidth`](bandwidth.md) — The bandwidth of the equalizer filter, in octaves.
- [`bypass`](bypass.md) — The bypass state of the equalizer filter band.
- [`filterType`](filtertype.md) — The equalizer filter type.
- [`AVAudioUnitEQFilterType`](../avaudiouniteqfiltertype.md) — Filter types available to use with the filter type property.
- [`gain`](gain.md) — The gain of the equalizer filter, in decibels.
