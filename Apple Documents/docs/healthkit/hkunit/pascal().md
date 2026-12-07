---
title: "pascal()"
path: /documentation/healthkit/hkunit/pascal()
url: https://developer.apple.com/documentation/healthkit/hkunit/pascal()
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# pascal()

*Type Method*

Returns a HealthKit unit for measuring pressure in pascals.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func pascal() -> Self
```

## Return Value

A HealthKit unit for measuring pressure in pascals.

## See Also

### Constructing pressure units

- [`pascalUnit(with:)`](pascalunit(with_)~11bdd1.md) — Returns a HealthKit unit for measuring pressure, using pascal units with the provided prefix.
- [`millimeterOfMercury()`](millimeterofmercury().md) — Returns a HealthKit unit for measuring pressure in millimeters of mercury.
- [`inchesOfMercury()`](inchesofmercury().md) — Returns a HealthKit unit for measuring pressure in inches of mercury.
- [`centimeterOfWater()`](centimeterofwater().md) — Returns a HealthKit unit for measuring pressure in centimeters of water.
- [`atmosphere()`](atmosphere().md) — Returns a HealthKit unit for measuring pressure in atmospheres.
- [`decibelAWeightedSoundPressureLevel()`](decibelaweightedsoundpressurelevel().md) — Returns a HealthKit unit for measuring the difference between the local pressure and the ambient atmospheric pressure caused by sound.
