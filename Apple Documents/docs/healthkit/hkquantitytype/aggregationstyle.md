---
title: "aggregationStyle"
path: /documentation/healthkit/hkquantitytype/aggregationstyle
url: https://developer.apple.com/documentation/healthkit/hkquantitytype/aggregationstyle
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# aggregationStyle

*Instance Property*

The aggregation style for the given quantity type.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
var aggregationStyle: HKQuantityAggregationStyle { get }
```

## Discussion

For more information on aggregation styles, see [`HKQuantityAggregationStyle`](../hkquantityaggregationstyle.md).

## See Also

### Accessing Quantity Type Data

- [`HKQuantityAggregationStyle`](../hkquantityaggregationstyle.md) — Constant values that describe how quantities can be aggregated over time.
- [`is(compatibleWith:)`](is(compatiblewith_)~26b570.md) — Returns a Boolean value that indicates whether the quantity type is compatible with the given unit.
