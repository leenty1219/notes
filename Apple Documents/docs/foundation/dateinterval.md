---
title: "DateInterval"
path: /documentation/foundation/dateinterval
url: https://developer.apple.com/documentation/foundation/dateinterval
kind: struct
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# DateInterval

*Structure*

The span of time between a specific start date and end date.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
struct DateInterval
```

## Overview

DateInterval represents a closed date interval in the form of [startDate, endDate].  It is possible for the start and end dates to be the same with a duration of 0.  DateInterval does not support reverse intervals i.e. intervals where the duration is less than 0 and the end date occurs earlier in time than the start date.

## Topics

### Creating a Date Interval

- [`init()`](dateinterval/init().md) — Initializes an interval with start and end dates set to the current date and the duration set to `0`.
- [`init(start:duration:)`](dateinterval/init(start_duration_)~eb1e13.md) — Initializes an interval with the specified start date and duration.
- [`init(start:end:)`](dateinterval/init(start_end_)~b3fe15.md) — Initializes an interval with the specified start and end date.

### Accessing Start Date, End Date, and Duration

- [`start`](dateinterval/start.md) — The start date.
- [`end`](dateinterval/end.md) — The end date.
- [`duration`](dateinterval/duration.md) — The duration.

### Determining Intersections

- [`intersection(with:)`](dateinterval/intersection(with_)~a812fc.md) — Returns an interval that represents the interval where the given date interval and the current instance intersect.
- [`intersects(_:)`](dateinterval/intersects(__)~05159f.md) — Indicates whether this interval intersects the specified interval.

### Determining Whether a Date Occurs Within a Date Interval

- [`contains(_:)`](dateinterval/contains(__)~6f3567.md) — Indicates whether this interval contains the given date.

### Using Reference Types

- [`NSDateInterval`](nsdateinterval.md) — An object representing the span of time between a specific start date and end date.

### Instance Methods

- [`compare(_:)`](dateinterval/compare(__)~fdc881.md) — Compares two intervals.

## Relationships

### Conforms To

- [`Comparable`](../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`IntentValueConvertible`](../appintents/intentvalueconvertible.md) — A protocol that allows the system to use types to as app intent parameters or properties.
- [`IntentValueExpressing`](../appintents/intentvalueexpressing.md) — A protocol for types that can create intent value expressions.
- [`ReferenceConvertible`](referenceconvertible.md) — A decoration applied to types that are backed by a Foundation reference type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Date Representations

- [`Date`](date.md) — A specific point in time, independent of any calendar or time zone.
- [`TimeInterval`](timeinterval.md) — A number of seconds.
