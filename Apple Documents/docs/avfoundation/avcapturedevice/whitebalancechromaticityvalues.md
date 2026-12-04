---
title: "AVCaptureDevice.WhiteBalanceChromaticityValues"
path: /documentation/avfoundation/avcapturedevice/whitebalancechromaticityvalues
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/whitebalancechromaticityvalues
kind: struct
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# AVCaptureDevice.WhiteBalanceChromaticityValues

*Structure*

A structure that defines CIE 1931 xy chromaticity values.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
struct WhiteBalanceChromaticityValues
```

## Topics

### Creating chromaticity values

- [`init()`](whitebalancechromaticityvalues/init().md) — Creates a structure for white balance chromaticity values.
- [`init(x:y:)`](whitebalancechromaticityvalues/init(x_y_)~0b9e13.md) — Creates a structure for white balance chromaticity values from its x and y coordinates.

### Inspecting the values

- [`x`](whitebalancechromaticityvalues/x.md) — The x component of the CIE 1931 chromaticity value.
- [`y`](whitebalancechromaticityvalues/y.md) — The y component of the CIE 1931 chromaticity value.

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
- [`AVCaptureDevice.WhiteBalanceGains`](whitebalancegains.md) — A structure that defines RGB white balance gain values.
- [`AVCaptureDevice.WhiteBalanceTemperatureAndTintValues`](whitebalancetemperatureandtintvalues.md) — A structure that defines temperature and tint values correlated to a white-balance color.
