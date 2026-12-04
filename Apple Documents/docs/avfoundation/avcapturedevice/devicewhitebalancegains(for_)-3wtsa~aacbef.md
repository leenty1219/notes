---
title: "deviceWhiteBalanceGains(for:)"
path: /documentation/avfoundation/avcapturedevice/devicewhitebalancegains(for:)-3wtsa
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/devicewhitebalancegains(for:)-3wtsa
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# deviceWhiteBalanceGains(for:)

*Instance Method*

Converts device-independent temperature and tint values to device-specific white balance RGB gain values.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
func deviceWhiteBalanceGains(for tempAndTintValues: AVCaptureDevice.WhiteBalanceTemperatureAndTintValues) -> AVCaptureDevice.WhiteBalanceGains
```

## Parameters

- `tempAndTintValues`: An [`AVCaptureDevice.WhiteBalanceTemperatureAndTintValues`](whitebalancetemperatureandtintvalues.md) structure containing the temperature and tint values.

## Return Value

A fully populated [`AVCaptureDevice.WhiteBalanceGains`](whitebalancegains.md) structure containing device-specific RGB gain values.

## Discussion

Call this method to convert device-independent temperature and tint values to device-specific RGB white balance gain values.

You may pass any temperature and tint values and corresponding white balance gains will be produced. Note, though, that some temperature and tint combinations yield out-of-range device RGB values that will cause an exception to be thrown if passed directly to [`setWhiteBalanceModeLocked(with:completionHandler:)`](setwhitebalancemodelocked(with_completionhandler_)~a5cbac.md).  Be sure to verify that the red, green, and blue gain values are within the range of [`1.0` - [`maxWhiteBalanceGain`](maxwhitebalancegain.md)].

## See Also

### Performing conversions

- [`chromaticityValues(for:)`](chromaticityvalues(for_)~735088.md) — Converts device-specific white balance RGB gain values to device-independent chromaticity values.
- [`temperatureAndTintValues(for:)`](temperatureandtintvalues(for_)~fd6171.md) — Converts device-specific white balance RGB gain values to device-independent temperature and tint values.
- [`deviceWhiteBalanceGains(for:)`](devicewhitebalancegains(for_)-9gdtw~011adc.md) — Converts device-independent chromaticity values to device-specific white balance RGB gain values.
- [`AVCaptureDevice.WhiteBalanceGains`](whitebalancegains.md) — A structure that defines RGB white balance gain values.
- [`AVCaptureDevice.WhiteBalanceChromaticityValues`](whitebalancechromaticityvalues.md) — A structure that defines CIE 1931 xy chromaticity values.
- [`AVCaptureDevice.WhiteBalanceTemperatureAndTintValues`](whitebalancetemperatureandtintvalues.md) — A structure that defines temperature and tint values correlated to a white-balance color.
