---
title: "AVCaptureDevice.WhiteBalanceTemperatureAndTintValues"
path: /documentation/avfoundation/avcapturedevice/whitebalancetemperatureandtintvalues
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/whitebalancetemperatureandtintvalues
kind: struct
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# AVCaptureDevice.WhiteBalanceTemperatureAndTintValues

*Structure*

A structure that defines temperature and tint values correlated to a white-balance color.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
struct WhiteBalanceTemperatureAndTintValues
```

## Topics

### Accessing standard values

- [`cloudy`](whitebalancetemperatureandtintvalues/cloudy.md) — Temperature and tint values ideal for scenes illuminated with natural cloudy daylight.
- [`daylight`](whitebalancetemperatureandtintvalues/daylight.md) — Temperature and tint values ideal for scenes illuminated with natural daylight.
- [`fluorescent`](whitebalancetemperatureandtintvalues/fluorescent.md) — Temperature and tint values ideal for scenes illuminated with a fluorescent light source.
- [`shadow`](whitebalancetemperatureandtintvalues/shadow.md) — Temperature and tint values ideal for scenes illuminated with daylight but in heavy shade.
- [`tungsten`](whitebalancetemperatureandtintvalues/tungsten.md) — Temperature and tint values ideal for scenes illuminated with a tungsten light source.

### Creating temperature and tint values

- [`init()`](whitebalancetemperatureandtintvalues/init().md) — Creates a default value.
- [`init(temperature:tint:)`](whitebalancetemperatureandtintvalues/init(temperature_tint_)~78461b.md) — Creates a structure with a white balance temperature and tint.

### Inspecting the values

- [`temperature`](whitebalancetemperatureandtintvalues/temperature.md) — The white balance color correlated temperature in kelvin.
- [`tint`](whitebalancetemperatureandtintvalues/tint.md) — The white balance tint value in the range of `-150.0` through `+150.0`.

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
- [`AVCaptureDevice.WhiteBalanceChromaticityValues`](whitebalancechromaticityvalues.md) — A structure that defines CIE 1931 xy chromaticity values.
