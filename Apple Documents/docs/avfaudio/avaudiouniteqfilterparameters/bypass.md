---
title: "bypass"
path: /documentation/avfaudio/avaudiouniteqfilterparameters/bypass
url: https://developer.apple.com/documentation/avfaudio/avaudiouniteqfilterparameters/bypass
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# bypass

*Instance Property*

The bypass state of the equalizer filter band.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var bypass: Bool { get set }
```

## Discussion

[`true`](../../swift/true.md) if the bypass is active; otherwise, [`false`](../../swift/false.md).

## See Also

### Configuring a filter band

- [`bandwidth`](bandwidth.md) — The bandwidth of the equalizer filter, in octaves.
- [`filterType`](filtertype.md) — The equalizer filter type.
- [`AVAudioUnitEQFilterType`](../avaudiouniteqfiltertype.md) — Filter types available to use with the filter type property.
- [`frequency`](frequency.md) — The frequency of the equalizer filter, in hertz.
- [`gain`](gain.md) — The gain of the equalizer filter, in decibels.
