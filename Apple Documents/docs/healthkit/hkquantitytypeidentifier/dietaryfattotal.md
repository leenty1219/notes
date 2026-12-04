---
title: "dietaryFatTotal"
path: /documentation/healthkit/hkquantitytypeidentifier/dietaryfattotal
url: https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier/dietaryfattotal
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# dietaryFatTotal

*Type Property*

A quantity sample type that measures the total amount of fat consumed.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let dietaryFatTotal: HKQuantityTypeIdentifier
```

## Discussion

These samples include polyunsaturated, monounsaturated, and saturated fats. These samples use mass units (described in [`HKUnit`](../hkunit.md)) and measure cumulative values (described in [`HKQuantityAggregationStyle`](../hkquantityaggregationstyle.md)).

## See Also

### Related Documentation

- [`HKQuantityTypeIdentifier`](../hkquantitytypeidentifier.md) — The identifiers that create quantity type objects.
- [`HKQuantitySample`](../hkquantitysample.md) — A sample that represents a quantity, including the value and the units.
- [`HKQuantity`](../hkquantity.md) — An object that stores a value for a given unit.

### Macronutrients

- [`dietaryEnergyConsumed`](dietaryenergyconsumed.md) — A quantity sample type that measures the amount of energy consumed.
- [`dietaryCarbohydrates`](dietarycarbohydrates.md) — A quantity sample type that measures the amount of carbohydrates consumed.
- [`dietaryFiber`](dietaryfiber.md) — A quantity sample type that measures the amount of fiber consumed.
- [`dietarySugar`](dietarysugar.md) — A quantity sample type that measures the amount of sugar consumed.
- [`dietaryFatMonounsaturated`](dietaryfatmonounsaturated.md) — A quantity sample type that measures the amount of monounsaturated fat consumed.
- [`dietaryFatPolyunsaturated`](dietaryfatpolyunsaturated.md) — A quantity sample type that measures the amount of polyunsaturated fat consumed.
- [`dietaryFatSaturated`](dietaryfatsaturated.md) — A quantity sample type that measures the amount of saturated fat consumed.
- [`dietaryCholesterol`](dietarycholesterol.md) — A quantity sample type that measures the amount of cholesterol consumed.
- [`dietaryProtein`](dietaryprotein.md) — A quantity sample type that measures the amount of protein consumed.
