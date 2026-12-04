---
title: "gramUnit(with:)"
path: /documentation/healthkit/hkunit/gramunit(with:)
url: https://developer.apple.com/documentation/healthkit/hkunit/gramunit(with:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# gramUnit(with:)

*Type Method*

Returns a HealthKit unit for measuring mass, using gram units with the provided prefix.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func gramUnit(with prefix: HKMetricPrefix) -> Self
```

## Parameters

- `prefix`: A valid metric prefix value. For the complete list of prefix values, see [`HKMetricPrefix`](../hkmetricprefix.md).

## Return Value

A HealthKit unit for measuring mass based on grams and the given prefix.

## Discussion

This method is used to create prefixed versions of grams, typically kilogram units, as shown below.

**Swift**

```swift
let kg = HKUnit.gramUnitWithMetricPrefix(.Kilo)
let kg = HKUnit.gramUnitWithMetricPrefix(.Kilo)
```

**Objective-C**

```objc
HKUnit *kg = [HKUnit gramUnitWithMetricPrefix:HKMetricPrefixKilo];
```

## See Also

### Constructing mass units

- [`gram()`](gram().md) — Returns a HealthKit unit for measuring mass in grams.
- [`ounce()`](ounce().md) — Returns a HealthKit unit for measuring mass in ounces.
- [`pound()`](pound().md) — Returns a HealthKit unit for measuring mass in pounds.
- [`stone()`](stone().md) — Returns a HealthKit unit for measuring mass in stones.
- [`moleUnit(withMolarMass:)`](moleunit(withmolarmass_)~57b483.md) — Returns a HealthKit unit for measuring mass in moles for a given molar mass.
- [`moleUnit(with:molarMass:)`](moleunit(with_molarmass_)~2166ac.md) — Returns a HealthKit unit for measuring mass in moles, with the given prefix and molar mass.
- [`HKUnitMolarMassBloodGlucose`](../hkunitmolarmassbloodglucose.md) — The molecular mass of blood glucose, typically used to create mole units for blood glucose.
