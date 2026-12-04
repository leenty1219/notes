---
title: "HKMetadataKeyWeatherTemperature"
path: /documentation/healthkit/hkmetadatakeyweathertemperature
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeyweathertemperature
kind: var
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+"
---

# HKMetadataKeyWeatherTemperature

*Global Variable*

A key that represents the weather temperature during the sample.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+

```swift
let HKMetadataKeyWeatherTemperature: String
```

## Discussion

This key takes an `HKQuantity` value expressed in a unit of temperature. Set this key on an [`HKWorkout`](hkworkout.md) object to represent the overall temperature during the workout.

## See Also

### Weather Keys

- [`HKMetadataKeyBarometricPressure`](hkmetadatakeybarometricpressure.md) — The metadata key for the barometric pressure associated with a sample.
- [`HKMetadataKeyWeatherCondition`](hkmetadatakeyweathercondition.md) — A key that represents the weather condition during the sample.
- [`HKMetadataKeyWeatherHumidity`](hkmetadatakeyweatherhumidity.md) — A key that represents the weather humidity during the sample.
