---
title: "HKQuantityAggregationStyle"
path: /documentation/healthkit/hkquantityaggregationstyle
url: https://developer.apple.com/documentation/healthkit/hkquantityaggregationstyle
kind: enum
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKQuantityAggregationStyle

*Enumeration*

Constant values that describe how quantities can be aggregated over time.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum HKQuantityAggregationStyle
```

## Overview

A quantity type’s aggregation style determines the type of statistics queries that you can perform. Discrete types support average, minimum, and maximum queries. Cumulative types support only sum queries. For more information, see [`HKStatisticsQuery`](hkstatisticsquery.md).

## Topics

### Aggregation Styles

- [`HKQuantityAggregationStyle.cumulative`](hkquantityaggregationstyle/cumulative.md) — Cumulative samples that can be summed over time.
- [`HKQuantityAggregationStyle.discreteArithmetic`](hkquantityaggregationstyle/discretearithmetic.md) — Discrete samples that can be averaged over time using an arithmetic mean.
- [`HKQuantityAggregationStyle.discreteTemporallyWeighted`](hkquantityaggregationstyle/discretetemporallyweighted.md) — Discrete samples that can be averaged over a time interval using a temporally weighted integration function.
- [`HKQuantityAggregationStyle.discreteEquivalentContinuousLevel`](hkquantityaggregationstyle/discreteequivalentcontinuouslevel.md) — Discrete samples that can be combined over a time interval by computing the equivalent continuous sound level.

### Deprecated Styles

- [`discrete`](hkquantityaggregationstyle/discrete.md) — Discrete samples may be averaged over time. *(deprecated)*

### Initializers

- [`init(rawValue:)`](hkquantityaggregationstyle/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Quantity Type Data

- [`aggregationStyle`](hkquantitytype/aggregationstyle.md) — The aggregation style for the given quantity type.
- [`is(compatibleWith:)`](hkquantitytype/is(compatiblewith_)~26b570.md) — Returns a Boolean value that indicates whether the quantity type is compatible with the given unit.
