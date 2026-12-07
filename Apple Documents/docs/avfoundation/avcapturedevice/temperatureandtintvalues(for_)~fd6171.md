---
title: "temperatureAndTintValues(for:)"
path: /documentation/avfoundation/avcapturedevice/temperatureandtintvalues(for:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/temperatureandtintvalues(for:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# temperatureAndTintValues(for:)

*Instance Method*

Converts device-specific white balance RGB gain values to device-independent temperature and tint values.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
func temperatureAndTintValues(for whiteBalanceGains: AVCaptureDevice.WhiteBalanceGains) -> AVCaptureDevice.WhiteBalanceTemperatureAndTintValues
```

## Parameters

- `whiteBalanceGains`: The white balance gain values. You can’t specify a value of [`currentWhiteBalanceGains`](currentwhitebalancegains.md).

## Return Value

A structure that contains device-independent values.

## Discussion

Each change in the structure supports values between `1.0` and [`maxWhiteBalanceGain`](maxwhitebalancegain.md). This method throws an exception if you specify an unsupported value.

## See Also

### Performing conversions

- [`chromaticityValues(for:)`](chromaticityvalues(for_)~735088.md) — Converts device-specific white balance RGB gain values to device-independent chromaticity values.
- [`deviceWhiteBalanceGains(for:)`](devicewhitebalancegains(for_)-9gdtw~011adc.md) — Converts device-independent chromaticity values to device-specific white balance RGB gain values.
- [`deviceWhiteBalanceGains(for:)`](devicewhitebalancegains(for_)-3wtsa~aacbef.md) — Converts device-independent temperature and tint values to device-specific white balance RGB gain values.
- [`AVCaptureDevice.WhiteBalanceGains`](whitebalancegains.md) — A structure that defines RGB white balance gain values.
- [`AVCaptureDevice.WhiteBalanceChromaticityValues`](whitebalancechromaticityvalues.md) — A structure that defines CIE 1931 xy chromaticity values.
- [`AVCaptureDevice.WhiteBalanceTemperatureAndTintValues`](whitebalancetemperatureandtintvalues.md) — A structure that defines temperature and tint values correlated to a white-balance color.
