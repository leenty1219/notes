---
title: "AVCaptureDevice.WhiteBalanceGains"
path: /documentation/avfoundation/avcapturedevice/whitebalancegains
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/whitebalancegains
kind: struct
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# AVCaptureDevice.WhiteBalanceGains

*Structure*

A structure that defines RGB white balance gain values.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
struct WhiteBalanceGains
```

## Topics

### Creating white balance gains

- [`init()`](whitebalancegains/init().md) — The default initializer for white balance gains.
- [`init(redGain:greenGain:blueGain:)`](whitebalancegains/init(redgain_greengain_bluegain_)~04dfc8.md) — Initializes a white balance gain from its red, green, and blue gain components.

### Isolating gain by color channel

- [`blueGain`](whitebalancegains/bluegain.md) — The blue gain component of the white balance value.
- [`greenGain`](whitebalancegains/greengain.md) — The green gain component of the white balance value.
- [`redGain`](whitebalancegains/redgain.md) — The red gain component of the white balance value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Performing conversions

- [`chromaticityValues(for:)`](chromaticityvalues(for_)~735088.md) — Converts device-specific white balance RGB gain values to device-independent chromaticity values.
- [`temperatureAndTintValues(for:)`](temperatureandtintvalues(for_)~fd6171.md) — Converts device-specific white balance RGB gain values to device-independent temperature and tint values.
- [`deviceWhiteBalanceGains(for:)`](devicewhitebalancegains(for_)-9gdtw~011adc.md) — Converts device-independent chromaticity values to device-specific white balance RGB gain values.
- [`deviceWhiteBalanceGains(for:)`](devicewhitebalancegains(for_)-3wtsa~aacbef.md) — Converts device-independent temperature and tint values to device-specific white balance RGB gain values.
- [`AVCaptureDevice.WhiteBalanceChromaticityValues`](whitebalancechromaticityvalues.md) — A structure that defines CIE 1931 xy chromaticity values.
- [`AVCaptureDevice.WhiteBalanceTemperatureAndTintValues`](whitebalancetemperatureandtintvalues.md) — A structure that defines temperature and tint values correlated to a white-balance color.
