---
title: "bandwidth"
path: /documentation/avfaudio/avaudiouniteqfilterparameters/bandwidth
url: https://developer.apple.com/documentation/avfaudio/avaudiouniteqfilterparameters/bandwidth
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# bandwidth

*Instance Property*

The bandwidth of the equalizer filter, in octaves.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var bandwidth: Float { get set }
```

## Discussion

The value range of values is `0.05` to `5.0` octaves.

## See Also

### Configuring a filter band

- [`bypass`](bypass.md) — The bypass state of the equalizer filter band.
- [`filterType`](filtertype.md) — The equalizer filter type.
- [`AVAudioUnitEQFilterType`](../avaudiouniteqfiltertype.md) — Filter types available to use with the filter type property.
- [`frequency`](frequency.md) — The frequency of the equalizer filter, in hertz.
- [`gain`](gain.md) — The gain of the equalizer filter, in decibels.
