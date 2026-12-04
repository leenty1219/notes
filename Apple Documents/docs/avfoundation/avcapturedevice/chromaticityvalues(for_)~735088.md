---
title: "chromaticityValues(for:)"
path: /documentation/avfoundation/avcapturedevice/chromaticityvalues(for:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/chromaticityvalues(for:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# chromaticityValues(for:)

*Instance Method*

Converts device-specific white balance RGB gain values to device-independent chromaticity values.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
func chromaticityValues(for whiteBalanceGains: AVCaptureDevice.WhiteBalanceGains) -> AVCaptureDevice.WhiteBalanceChromaticityValues
```

## Parameters

- `whiteBalanceGains`: The white balance gain values. You can’t specify a value of [`currentWhiteBalanceGains`](currentwhitebalancegains.md).

## Return Value

A structure that contains device-independent values.

## Discussion

Call this method to convert device-specific white balance RGB gain values to device-independent chromaticity (little x, little y) values.

Each change in the structure supports values between `1.0` and [`maxWhiteBalanceGain`](maxwhitebalancegain.md). This method throws an exception if you specify an unsupported value.

## See Also

### Performing conversions

- [`temperatureAndTintValues(for:)`](temperatureandtintvalues(for_)~fd6171.md) — Converts device-specific white balance RGB gain values to device-independent temperature and tint values.
- [`deviceWhiteBalanceGains(for:)`](devicewhitebalancegains(for_)-9gdtw~011adc.md) — Converts device-independent chromaticity values to device-specific white balance RGB gain values.
- [`deviceWhiteBalanceGains(for:)`](devicewhitebalancegains(for_)-3wtsa~aacbef.md) — Converts device-independent temperature and tint values to device-specific white balance RGB gain values.
- [`AVCaptureDevice.WhiteBalanceGains`](whitebalancegains.md) — A structure that defines RGB white balance gain values.
- [`AVCaptureDevice.WhiteBalanceChromaticityValues`](whitebalancechromaticityvalues.md) — A structure that defines CIE 1931 xy chromaticity values.
- [`AVCaptureDevice.WhiteBalanceTemperatureAndTintValues`](whitebalancetemperatureandtintvalues.md) — A structure that defines temperature and tint values correlated to a white-balance color.
