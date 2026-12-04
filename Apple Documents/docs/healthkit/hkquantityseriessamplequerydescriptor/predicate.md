---
title: "predicate"
path: /documentation/healthkit/hkquantityseriessamplequerydescriptor/predicate
url: https://developer.apple.com/documentation/healthkit/hkquantityseriessamplequerydescriptor/predicate
kind: property
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# predicate

*Instance Property*

A predicate that defines the set of series samples that the query returns.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
var predicate: HKSamplePredicate<HKQuantitySample>
```

## See Also

### Accessing Query Properties

- [`options`](options-swift.property.md) — A set of options for the query. For a list of possible values, see [`HKQuantitySeriesSampleQueryDescriptor.Options`](options-swift.struct.md).
