---
title: "pascalUnit(with:)"
path: /documentation/healthkit/hkunit/pascalunit(with:)
url: https://developer.apple.com/documentation/healthkit/hkunit/pascalunit(with:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# pascalUnit(with:)

*Type Method*

Returns a HealthKit unit for measuring pressure, using pascal units with the provided prefix.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func pascalUnit(with prefix: HKMetricPrefix) -> Self
```

## Parameters

- `prefix`: A valid metric prefix value. For the complete list of prefix values, see [`HKMetricPrefix`](../hkmetricprefix.md).

## Return Value

A HealthKit unit for measuring pressure based on pascals and the provided prefix.

## See Also

### Constructing pressure units

- [`pascal()`](pascal().md) — Returns a HealthKit unit for measuring pressure in pascals.
- [`millimeterOfMercury()`](millimeterofmercury().md) — Returns a HealthKit unit for measuring pressure in millimeters of mercury.
- [`inchesOfMercury()`](inchesofmercury().md) — Returns a HealthKit unit for measuring pressure in inches of mercury.
- [`centimeterOfWater()`](centimeterofwater().md) — Returns a HealthKit unit for measuring pressure in centimeters of water.
- [`atmosphere()`](atmosphere().md) — Returns a HealthKit unit for measuring pressure in atmospheres.
- [`decibelAWeightedSoundPressureLevel()`](decibelaweightedsoundpressurelevel().md) — Returns a HealthKit unit for measuring the difference between the local pressure and the ambient atmospheric pressure caused by sound.
