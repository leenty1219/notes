---
title: "HKQueryOptions"
path: /documentation/healthkit/hkqueryoptions
url: https://developer.apple.com/documentation/healthkit/hkqueryoptions
kind: struct
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKQueryOptions

*Structure*

Constants that describe how a sample’s time period overlaps with the target time period.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct HKQueryOptions
```

## Topics

### Constants

- [`strictStartDate`](hkqueryoptions/strictstartdate.md) — The sample’s start time must fall within the target time period.
- [`strictEndDate`](hkqueryoptions/strictenddate.md) — The sample’s end time must fall within the target time period.

### Initializers

- [`init(rawValue:)`](hkqueryoptions/init(rawvalue_)~856649.md) — Returns a newly initialized query option using the provided integer.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Creating sample predicates

- [`predicateForSamples(withStart:end:options:)`](hkquery/predicateforsamples(withstart_end_options_)~f9680d.md) — Returns a predicate for samples whose start and end dates fall within the specified time interval.
