---
title: "moleUnit(with:molarMass:)"
path: /documentation/healthkit/hkunit/moleunit(with:molarmass:)
url: https://developer.apple.com/documentation/healthkit/hkunit/moleunit(with:molarmass:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# moleUnit(with:molarMass:)

*Type Method*

Returns a HealthKit unit for measuring mass in moles, with the given prefix and molar mass.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func moleUnit(with prefix: HKMetricPrefix, molarMass gramsPerMole: Double) -> Self
```

## Parameters

- `prefix`: A valid metric prefix value. For the complete list of prefix values, see [`HKMetricPrefix`](../hkmetricprefix.md).
- `gramsPerMole`: The molar mass, in grams per mole, of the item to be weighed.

## Return Value

A HealthKit unit for measuring mass in moles.

## Discussion

This method allows the creation of units to measure mass in moles with a given metric prefix and molecular mass. For example, to measure blood glucose in millimoles, you need to use both the correct prefix (milli-) and the [`HKUnitMolarMassBloodGlucose`](../hkunitmolarmassbloodglucose.md) constant.).

**Swift**

```swift
let millimolesOfBloodGlucose =
    HKUnit.moleUnitWithMetricPrefix(HKMetricPrefix.Milli,
                                    molarMass: HKUnitMolarMassBloodGlucose)
```

**Objective-C**

```objc
HKUnit *millimolesOfBloodGlucose =
[HKUnit moleUnitWithMetricPrefix:HKMetricPrefixMilli molarMass:HKUnitMolarMassBloodGlucose];
```

## See Also

### Constructing mass units

- [`gram()`](gram().md) — Returns a HealthKit unit for measuring mass in grams.
- [`gramUnit(with:)`](gramunit(with_)~42ddb5.md) — Returns a HealthKit unit for measuring mass, using gram units with the provided prefix.
- [`ounce()`](ounce().md) — Returns a HealthKit unit for measuring mass in ounces.
- [`pound()`](pound().md) — Returns a HealthKit unit for measuring mass in pounds.
- [`stone()`](stone().md) — Returns a HealthKit unit for measuring mass in stones.
- [`moleUnit(withMolarMass:)`](moleunit(withmolarmass_)~57b483.md) — Returns a HealthKit unit for measuring mass in moles for a given molar mass.
- [`HKUnitMolarMassBloodGlucose`](../hkunitmolarmassbloodglucose.md) — The molecular mass of blood glucose, typically used to create mole units for blood glucose.
