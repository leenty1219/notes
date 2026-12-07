---
title: "pound()"
path: /documentation/healthkit/hkunit/pound()
url: https://developer.apple.com/documentation/healthkit/hkunit/pound()
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# pound()

*Type Method*

Returns a HealthKit unit for measuring mass in pounds.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func pound() -> Self
```

## Return Value

A HealthKit unit for measuring mass in pounds.

## See Also

### Constructing mass units

- [`gram()`](gram().md) — Returns a HealthKit unit for measuring mass in grams.
- [`gramUnit(with:)`](gramunit(with_)~42ddb5.md) — Returns a HealthKit unit for measuring mass, using gram units with the provided prefix.
- [`ounce()`](ounce().md) — Returns a HealthKit unit for measuring mass in ounces.
- [`stone()`](stone().md) — Returns a HealthKit unit for measuring mass in stones.
- [`moleUnit(withMolarMass:)`](moleunit(withmolarmass_)~57b483.md) — Returns a HealthKit unit for measuring mass in moles for a given molar mass.
- [`moleUnit(with:molarMass:)`](moleunit(with_molarmass_)~2166ac.md) — Returns a HealthKit unit for measuring mass in moles, with the given prefix and molar mass.
- [`HKUnitMolarMassBloodGlucose`](../hkunitmolarmassbloodglucose.md) — The molecular mass of blood glucose, typically used to create mole units for blood glucose.
