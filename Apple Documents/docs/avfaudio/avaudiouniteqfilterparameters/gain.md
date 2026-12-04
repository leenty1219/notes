---
title: "gain"
path: /documentation/avfaudio/avaudiouniteqfilterparameters/gain
url: https://developer.apple.com/documentation/avfaudio/avaudiouniteqfilterparameters/gain
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# gain

*Instance Property*

The gain of the equalizer filter, in decibels.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var gain: Float { get set }
```

## Discussion

The default value is `0 dB`. The valid range of values is `-96 dB` through `24 dB`.

## See Also

### Configuring a filter band

- [`bandwidth`](bandwidth.md) — The bandwidth of the equalizer filter, in octaves.
- [`bypass`](bypass.md) — The bypass state of the equalizer filter band.
- [`filterType`](filtertype.md) — The equalizer filter type.
- [`AVAudioUnitEQFilterType`](../avaudiouniteqfiltertype.md) — Filter types available to use with the filter type property.
- [`frequency`](frequency.md) — The frequency of the equalizer filter, in hertz.
