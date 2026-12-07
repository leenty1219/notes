---
title: "bodyFatPercentage"
path: /documentation/healthkit/hkquantitytypeidentifier/bodyfatpercentage
url: https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier/bodyfatpercentage
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# bodyFatPercentage

*Type Property*

A quantity sample type that measures the user’s body fat percentage.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let bodyFatPercentage: HKQuantityTypeIdentifier
```

## Discussion

These samples use percent units (described in [`HKUnit`](../hkunit.md)) and measure discrete values (described in [`HKQuantityAggregationStyle`](../hkquantityaggregationstyle.md)).

## See Also

### Related Documentation

- [`HKQuantityTypeIdentifier`](../hkquantitytypeidentifier.md) — The identifiers that create quantity type objects.
- [`HKQuantitySample`](../hkquantitysample.md) — A sample that represents a quantity, including the value and the units.
- [`HKQuantity`](../hkquantity.md) — An object that stores a value for a given unit.

### Body measurements

- [`height`](height.md) — A quantity sample type that measures the user’s height.
- [`bodyMass`](bodymass.md) — A quantity sample type that measures the user’s weight.
- [`bodyMassIndex`](bodymassindex.md) — A quantity sample type that measures the user’s body mass index.
- [`leanBodyMass`](leanbodymass.md) — A quantity sample type that measures the user’s lean body mass.
- [`waistCircumference`](waistcircumference.md) — A quantity sample type that measures the user’s waist circumference.
