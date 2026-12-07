---
title: "atmosphere()"
path: /documentation/healthkit/hkunit/atmosphere()
url: https://developer.apple.com/documentation/healthkit/hkunit/atmosphere()
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# atmosphere()

*Type Method*

Returns a HealthKit unit for measuring pressure in atmospheres.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func atmosphere() -> Self
```

## Return Value

A HealthKit unit for measuring pressure in atmospheres.

## Discussion

One atmosphere is the average atmospheric pressure at sea level.

## See Also

### Constructing pressure units

- [`pascal()`](pascal().md) — Returns a HealthKit unit for measuring pressure in pascals.
- [`pascalUnit(with:)`](pascalunit(with_)~11bdd1.md) — Returns a HealthKit unit for measuring pressure, using pascal units with the provided prefix.
- [`millimeterOfMercury()`](millimeterofmercury().md) — Returns a HealthKit unit for measuring pressure in millimeters of mercury.
- [`inchesOfMercury()`](inchesofmercury().md) — Returns a HealthKit unit for measuring pressure in inches of mercury.
- [`centimeterOfWater()`](centimeterofwater().md) — Returns a HealthKit unit for measuring pressure in centimeters of water.
- [`decibelAWeightedSoundPressureLevel()`](decibelaweightedsoundpressurelevel().md) — Returns a HealthKit unit for measuring the difference between the local pressure and the ambient atmospheric pressure caused by sound.
