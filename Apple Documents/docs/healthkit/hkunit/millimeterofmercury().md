---
title: "millimeterOfMercury()"
path: /documentation/healthkit/hkunit/millimeterofmercury()
url: https://developer.apple.com/documentation/healthkit/hkunit/millimeterofmercury()
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# millimeterOfMercury()

*Type Method*

Returns a HealthKit unit for measuring pressure in millimeters of mercury.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func millimeterOfMercury() -> Self
```

## Return Value

A HealthKit unit for measuring pressure in millimeters of mercury.

## Discussion

One millimeter of mercury is the pressure needed to raise a column of mercury by 1 millimeter. Even through it is not an SI unit, the millimeter of mercury unit is used in many scientific fields. In HealthKit, it is commonly used to measure blood pressure.

## See Also

### Constructing pressure units

- [`pascal()`](pascal().md) — Returns a HealthKit unit for measuring pressure in pascals.
- [`pascalUnit(with:)`](pascalunit(with_)~11bdd1.md) — Returns a HealthKit unit for measuring pressure, using pascal units with the provided prefix.
- [`inchesOfMercury()`](inchesofmercury().md) — Returns a HealthKit unit for measuring pressure in inches of mercury.
- [`centimeterOfWater()`](centimeterofwater().md) — Returns a HealthKit unit for measuring pressure in centimeters of water.
- [`atmosphere()`](atmosphere().md) — Returns a HealthKit unit for measuring pressure in atmospheres.
- [`decibelAWeightedSoundPressureLevel()`](decibelaweightedsoundpressurelevel().md) — Returns a HealthKit unit for measuring the difference between the local pressure and the ambient atmospheric pressure caused by sound.
