---
title: "is(compatibleWith:)"
path: /documentation/healthkit/hkquantitytype/is(compatiblewith:)
url: https://developer.apple.com/documentation/healthkit/hkquantitytype/is(compatiblewith:)
kind: method
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# is(compatibleWith:)

*Instance Method*

Returns a Boolean value that indicates whether the quantity type is compatible with the given unit.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
func `is`(compatibleWith unit: HKUnit) -> Bool
```

## Parameters

- `unit`: The HealthKit unit to be checked.

## Return Value

YES if the quantity type is compatible with the given unit; otherwise, NO.

## Discussion

When creating a HealthKit quantity sample, the sample’s type and quantity object must use compatible units. For more information, see [`HKQuantity`](../hkquantity.md).

## See Also

### Accessing Quantity Type Data

- [`aggregationStyle`](aggregationstyle.md) — The aggregation style for the given quantity type.
- [`HKQuantityAggregationStyle`](../hkquantityaggregationstyle.md) — Constant values that describe how quantities can be aggregated over time.
