---
title: "HKPredicateKeyPathQuantity"
path: /documentation/healthkit/hkpredicatekeypathquantity
url: https://developer.apple.com/documentation/healthkit/hkpredicatekeypathquantity
kind: var
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKPredicateKeyPathQuantity

*Global Variable*

The key path for accessing the sample’s quantity.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
let HKPredicateKeyPathQuantity: String
```

## Discussion

Use this constant whenever you want to include a sample’s quantity in a predicate format string. Add a `%K` placeholder to the format string, and then pass this constant as an argument.

Alternatively, use the [`predicateForQuantitySamples(with:quantity:)`](hkquery/predicateforquantitysamples(with_quantity_)~7e5ab0.md) method to create predicates that match a sample’s quantity.

## See Also

### Specifying Predicate Key Paths

- [`HKPredicateKeyPathCount`](hkpredicatekeypathcount.md) — A key path for the sample’s count.
