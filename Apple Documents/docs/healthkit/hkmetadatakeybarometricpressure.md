---
title: "HKMetadataKeyBarometricPressure"
path: /documentation/healthkit/hkmetadatakeybarometricpressure
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeybarometricpressure
kind: var
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# HKMetadataKeyBarometricPressure

*Global Variable*

The metadata key for the barometric pressure associated with a sample.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
let HKMetadataKeyBarometricPressure: String
```

## Discussion

This key takes an [`HKQuantity`](hkquantity.md) value that measures the barometric pressure in units of pressure, such as [`atmosphere()`](hkunit/atmosphere().md), [`pascal()`](hkunit/pascal().md), or [`millimeterOfMercury()`](hkunit/millimeterofmercury().md).

## See Also

### Weather Keys

- [`HKMetadataKeyWeatherCondition`](hkmetadatakeyweathercondition.md) — A key that represents the weather condition during the sample.
- [`HKMetadataKeyWeatherHumidity`](hkmetadatakeyweatherhumidity.md) — A key that represents the weather humidity during the sample.
- [`HKMetadataKeyWeatherTemperature`](hkmetadatakeyweathertemperature.md) — A key that represents the weather temperature during the sample.
