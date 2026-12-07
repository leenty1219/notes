---
title: "HKQuantitySeriesSampleQueryDescriptor.Result"
path: /documentation/healthkit/hkquantityseriessamplequerydescriptor/result
url: https://developer.apple.com/documentation/healthkit/hkquantityseriessamplequerydescriptor/result
kind: struct
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# HKQuantitySeriesSampleQueryDescriptor.Result

*Structure*

A set of results from a quantity series sample descriptor.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
struct Result
```

## Topics

### Accessing Sample Data

- [`sample`](result/sample.md) — The quantity sample that owns the series of data entries.
- [`quantity`](result/quantity.md) — The quantity stored by the data entry.
- [`dateInterval`](result/dateinterval.md) — The date interval for the entry.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Running Queries

- [`results(for:)`](results(for_)~c031f0.md) — Runs a one-shot query that returns an asynchronous sequence of matching series samples.
- [`HKQuantitySeriesSampleQueryDescriptor.Results`](results.md) — An asynchronous sequence that emits data from the quantity series query.
