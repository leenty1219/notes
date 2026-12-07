---
title: "CFCalendarUnit"
path: /documentation/corefoundation/cfcalendarunit
url: https://developer.apple.com/documentation/corefoundation/cfcalendarunit
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCalendarUnit

*Structure*

CFCalendarUnit constants are used to specify calendrical units, such as day or month, in various calendar calculations.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFCalendarUnit
```

## Topics

### Constants

- [`era`](cfcalendarunit/era.md) — Specifies the era unit.
- [`year`](cfcalendarunit/year.md) — Specifies the year unit.
- [`month`](cfcalendarunit/month.md) — Specifies the month unit.
- [`day`](cfcalendarunit/day.md) — Specifies the day unit.
- [`hour`](cfcalendarunit/hour.md) — Specifies the hour unit.
- [`minute`](cfcalendarunit/minute.md) — Specifies the minute unit.
- [`second`](cfcalendarunit/second.md) — Specifies the second unit.
- [`week`](cfcalendarunit/week.md) — Specifies the week unit. *(deprecated)*
- [`weekday`](cfcalendarunit/weekday.md) — Specifies the weekday unit.
- [`weekdayOrdinal`](cfcalendarunit/weekdayordinal.md) — Specifies the ordinal weekday unit.
- [`quarter`](cfcalendarunit/quarter.md) — Specifies the quarter-year unit.
- [`weekOfMonth`](cfcalendarunit/weekofmonth.md) — Specifies the original week of a month calendar unit.
- [`weekOfYear`](cfcalendarunit/weekofyear.md) — Specifies the original week of the year calendar unit.
- [`yearForWeekOfYear`](cfcalendarunit/yearforweekofyear.md) — Specifies the relative year for a week within a year calendar unit.

### Initializers

- [`init(rawValue:)`](cfcalendarunit/init(rawvalue_)~856649.md)

### Type Properties

- [`dayOfYear`](cfcalendarunit/dayofyear.md)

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

### Constants

- [Component Wrapping Options](1533520-component-wrapping-options.md) — The wrapping option specifies overflow behavior for calendar components in calendrical calculations
