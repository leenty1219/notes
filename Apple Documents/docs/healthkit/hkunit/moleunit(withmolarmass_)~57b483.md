---
title: "moleUnit(withMolarMass:)"
path: /documentation/healthkit/hkunit/moleunit(withmolarmass:)
url: https://developer.apple.com/documentation/healthkit/hkunit/moleunit(withmolarmass:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# moleUnit(withMolarMass:)

*Type Method*

Returns a HealthKit unit for measuring mass in moles for a given molar mass.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func moleUnit(withMolarMass gramsPerMole: Double) -> Self
```

## Parameters

- `gramsPerMole`: The molar mass (in g/mol) of the item to be weighed.

## Return Value

A HealthKit unit for measuring the mass of an item in moles.

## Discussion

To create a unit for measuring an item in moles, you need to know that item’s molar mass. For example, you can use the [`HKUnitMolarMassBloodGlucose`](../hkunitmolarmassbloodglucose.md) constant to create the mole unit for blood glucose, as shown below.

**Swift**

```swift
let molesOfBloodGlucose = HKUnit.moleUnitWithMolarMass(HKUnitMolarMassBloodGlucose)
```

**Objective-C**

```objc
HKUnit *molesOfBloodGlucose =
[HKUnit moleUnitWithMolarMass:HKUnitMolarMassBloodGlucose];
```

## See Also

### Constructing mass units

- [`gram()`](gram().md) — Returns a HealthKit unit for measuring mass in grams.
- [`gramUnit(with:)`](gramunit(with_)~42ddb5.md) — Returns a HealthKit unit for measuring mass, using gram units with the provided prefix.
- [`ounce()`](ounce().md) — Returns a HealthKit unit for measuring mass in ounces.
- [`pound()`](pound().md) — Returns a HealthKit unit for measuring mass in pounds.
- [`stone()`](stone().md) — Returns a HealthKit unit for measuring mass in stones.
- [`moleUnit(with:molarMass:)`](moleunit(with_molarmass_)~2166ac.md) — Returns a HealthKit unit for measuring mass in moles, with the given prefix and molar mass.
- [`HKUnitMolarMassBloodGlucose`](../hkunitmolarmassbloodglucose.md) — The molecular mass of blood glucose, typically used to create mole units for blood glucose.
