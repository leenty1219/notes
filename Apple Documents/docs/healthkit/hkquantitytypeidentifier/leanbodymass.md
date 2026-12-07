---
title: "leanBodyMass"
path: /documentation/healthkit/hkquantitytypeidentifier/leanbodymass
url: https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier/leanbodymass
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# leanBodyMass

*Type Property*

A quantity sample type that measures the user’s lean body mass.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let leanBodyMass: HKQuantityTypeIdentifier
```

## Discussion

These samples use mass units (described in [`HKUnit`](../hkunit.md)) and measure discrete values (described in [`HKQuantityAggregationStyle`](../hkquantityaggregationstyle.md)).

## See Also

### Related Documentation

- [`HKQuantityTypeIdentifier`](../hkquantitytypeidentifier.md) — The identifiers that create quantity type objects.
- [`HKQuantitySample`](../hkquantitysample.md) — A sample that represents a quantity, including the value and the units.
- [`HKQuantity`](../hkquantity.md) — An object that stores a value for a given unit.

### Body measurements

- [`height`](height.md) — A quantity sample type that measures the user’s height.
- [`bodyMass`](bodymass.md) — A quantity sample type that measures the user’s weight.
- [`bodyMassIndex`](bodymassindex.md) — A quantity sample type that measures the user’s body mass index.
- [`bodyFatPercentage`](bodyfatpercentage.md) — A quantity sample type that measures the user’s body fat percentage.
- [`waistCircumference`](waistcircumference.md) — A quantity sample type that measures the user’s waist circumference.
