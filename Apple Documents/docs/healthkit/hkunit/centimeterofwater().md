---
title: "centimeterOfWater()"
path: /documentation/healthkit/hkunit/centimeterofwater()
url: https://developer.apple.com/documentation/healthkit/hkunit/centimeterofwater()
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# centimeterOfWater()

*Type Method*

Returns a HealthKit unit for measuring pressure in centimeters of water.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func centimeterOfWater() -> Self
```

## Return Value

A HealthKit unit for measuring pressure in centimeters of water.

## Discussion

One centimeter of water is the pressure needed to raise a column of water by 1 centimeter.

## See Also

### Constructing pressure units

- [`pascal()`](pascal().md) — Returns a HealthKit unit for measuring pressure in pascals.
- [`pascalUnit(with:)`](pascalunit(with_)~11bdd1.md) — Returns a HealthKit unit for measuring pressure, using pascal units with the provided prefix.
- [`millimeterOfMercury()`](millimeterofmercury().md) — Returns a HealthKit unit for measuring pressure in millimeters of mercury.
- [`inchesOfMercury()`](inchesofmercury().md) — Returns a HealthKit unit for measuring pressure in inches of mercury.
- [`atmosphere()`](atmosphere().md) — Returns a HealthKit unit for measuring pressure in atmospheres.
- [`decibelAWeightedSoundPressureLevel()`](decibelaweightedsoundpressurelevel().md) — Returns a HealthKit unit for measuring the difference between the local pressure and the ambient atmospheric pressure caused by sound.
