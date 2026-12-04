---
title: "HKQuantitySeriesSampleQueryDescriptor.Options"
path: /documentation/healthkit/hkquantityseriessamplequerydescriptor/options-swift.struct
url: https://developer.apple.com/documentation/healthkit/hkquantityseriessamplequerydescriptor/options-swift.struct
kind: struct
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# HKQuantitySeriesSampleQueryDescriptor.Options

*Structure*

Options used when querying series data.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
struct Options
```

## Topics

### Setting Options

- [`includeSample`](options-swift.struct/includesample.md) — An option indicating that the results should include a reference to the quantity sample that contains the series data.
- [`orderByQuantitySampleStartDate`](options-swift.struct/orderbyquantitysamplestartdate.md) — An option indicating that the results are grouped by the containing quantity sample’s start date.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Creating Series Query Descriptors

- [`init(predicate:options:)`](init(predicate_options_)~40e3b6.md) — Creates a quantity series query descriptor.
