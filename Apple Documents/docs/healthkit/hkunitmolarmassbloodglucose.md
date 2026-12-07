---
title: "HKUnitMolarMassBloodGlucose"
path: /documentation/healthkit/hkunitmolarmassbloodglucose
url: https://developer.apple.com/documentation/healthkit/hkunitmolarmassbloodglucose
kind: var
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKUnitMolarMassBloodGlucose

*Global Variable*

The molecular mass of blood glucose, typically used to create mole units for blood glucose.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
var HKUnitMolarMassBloodGlucose: Double { get }
```

## See Also

### Constructing mass units

- [`gram()`](hkunit/gram().md) — Returns a HealthKit unit for measuring mass in grams.
- [`gramUnit(with:)`](hkunit/gramunit(with_)~42ddb5.md) — Returns a HealthKit unit for measuring mass, using gram units with the provided prefix.
- [`ounce()`](hkunit/ounce().md) — Returns a HealthKit unit for measuring mass in ounces.
- [`pound()`](hkunit/pound().md) — Returns a HealthKit unit for measuring mass in pounds.
- [`stone()`](hkunit/stone().md) — Returns a HealthKit unit for measuring mass in stones.
- [`moleUnit(withMolarMass:)`](hkunit/moleunit(withmolarmass_)~57b483.md) — Returns a HealthKit unit for measuring mass in moles for a given molar mass.
- [`moleUnit(with:molarMass:)`](hkunit/moleunit(with_molarmass_)~2166ac.md) — Returns a HealthKit unit for measuring mass in moles, with the given prefix and molar mass.
