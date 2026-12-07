---
title: "decibelAWeightedSoundPressureLevel()"
path: /documentation/healthkit/hkunit/decibelaweightedsoundpressurelevel()
url: https://developer.apple.com/documentation/healthkit/hkunit/decibelaweightedsoundpressurelevel()
kind: method
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# decibelAWeightedSoundPressureLevel()

*Type Method*

Returns a HealthKit unit for measuring the difference between the local pressure and the ambient atmospheric pressure caused by sound.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class func decibelAWeightedSoundPressureLevel() -> Self
```

## See Also

### Related Documentation

- [`decibelHearingLevel()`](decibelhearinglevel().md) — Returns a HealthKit unit for measuring the intensity of a sound.

### Constructing pressure units

- [`pascal()`](pascal().md) — Returns a HealthKit unit for measuring pressure in pascals.
- [`pascalUnit(with:)`](pascalunit(with_)~11bdd1.md) — Returns a HealthKit unit for measuring pressure, using pascal units with the provided prefix.
- [`millimeterOfMercury()`](millimeterofmercury().md) — Returns a HealthKit unit for measuring pressure in millimeters of mercury.
- [`inchesOfMercury()`](inchesofmercury().md) — Returns a HealthKit unit for measuring pressure in inches of mercury.
- [`centimeterOfWater()`](centimeterofwater().md) — Returns a HealthKit unit for measuring pressure in centimeters of water.
- [`atmosphere()`](atmosphere().md) — Returns a HealthKit unit for measuring pressure in atmospheres.
