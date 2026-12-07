---
title: "deviceWhiteBalanceGains(for:)"
path: /documentation/avfoundation/avcapturedevice/devicewhitebalancegains(for:)-9gdtw
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/devicewhitebalancegains(for:)-9gdtw
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# deviceWhiteBalanceGains(for:)

*Instance Method*

Converts device-independent chromaticity values to device-specific white balance RGB gain values.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
func deviceWhiteBalanceGains(for chromaticityValues: AVCaptureDevice.WhiteBalanceChromaticityValues) -> AVCaptureDevice.WhiteBalanceGains
```

## Parameters

- `chromaticityValues`: The chromaticity values for which to get white balance RGB gain values.

## Return Value

A structure that contains device-specific RGB gain values.

## Discussion

This property specifies the current red, green, and blue gain values used for white balance. You can use the values to adjust color casts for a given scene.

Each channel supports values between `1.0` and -[`maxWhiteBalanceGain`](maxwhitebalancegain.md).

This property is key-value observable.

## See Also

### Performing conversions

- [`chromaticityValues(for:)`](chromaticityvalues(for_)~735088.md) — Converts device-specific white balance RGB gain values to device-independent chromaticity values.
- [`temperatureAndTintValues(for:)`](temperatureandtintvalues(for_)~fd6171.md) — Converts device-specific white balance RGB gain values to device-independent temperature and tint values.
- [`deviceWhiteBalanceGains(for:)`](devicewhitebalancegains(for_)-3wtsa~aacbef.md) — Converts device-independent temperature and tint values to device-specific white balance RGB gain values.
- [`AVCaptureDevice.WhiteBalanceGains`](whitebalancegains.md) — A structure that defines RGB white balance gain values.
- [`AVCaptureDevice.WhiteBalanceChromaticityValues`](whitebalancechromaticityvalues.md) — A structure that defines CIE 1931 xy chromaticity values.
- [`AVCaptureDevice.WhiteBalanceTemperatureAndTintValues`](whitebalancetemperatureandtintvalues.md) — A structure that defines temperature and tint values correlated to a white-balance color.
