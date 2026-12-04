---
title: "filterType"
path: /documentation/avfaudio/avaudiouniteqfilterparameters/filtertype
url: https://developer.apple.com/documentation/avfaudio/avaudiouniteqfilterparameters/filtertype
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# filterType

*Instance Property*

The equalizer filter type.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var filterType: AVAudioUnitEQFilterType { get set }
```

## Discussion

The default value is [`AVAudioUnitEQFilterType.parametric`](../avaudiouniteqfiltertype/parametric.md).

## See Also

### Configuring a filter band

- [`bandwidth`](bandwidth.md) — The bandwidth of the equalizer filter, in octaves.
- [`bypass`](bypass.md) — The bypass state of the equalizer filter band.
- [`AVAudioUnitEQFilterType`](../avaudiouniteqfiltertype.md) — Filter types available to use with the filter type property.
- [`frequency`](frequency.md) — The frequency of the equalizer filter, in hertz.
- [`gain`](gain.md) — The gain of the equalizer filter, in decibels.
