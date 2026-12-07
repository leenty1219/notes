---
title: "Calendar.Component"
path: /documentation/foundation/calendar/component
url: https://developer.apple.com/documentation/foundation/calendar/component
kind: enum
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Calendar.Component

*Enumeration*

An enumeration for the various components of a calendar date.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum Component
```

## Overview

You use one or more [`Calendar.Component`](component.md) values with the [`component(_:from:)`](component(__from_)~0275d3.md) or [`dateComponents(_:from:)`](datecomponents(__from_)~cc8f95.md) methods to specify parts to extract from a given [`Date`](../date.md).

The following code listing shows how to use the year, month, and day components to get the corresponding units of the current Gregorian calendar date as a [`DateComponents`](../datecomponents.md) instance.

```swift
let myCalendar = Calendar(identifier: .gregorian)
let ymd = myCalendar.dateComponents([.year, .month, .day], from: Date())
```

## Topics

### Specifying Years and Months

- [`Calendar.Component.era`](component/era.md) — Identifier for the era unit.
- [`Calendar.Component.year`](component/year.md) — Identifier for the year unit.
- [`Calendar.Component.yearForWeekOfYear`](component/yearforweekofyear.md) — Identifier for the week-counting year unit.
- [`Calendar.Component.quarter`](component/quarter.md) — Identifier for the quarter of the calendar.
- [`Calendar.Component.month`](component/month.md) — Identifier for the month unit.

### Specifying Weeks and Days

- [`Calendar.Component.weekOfYear`](component/weekofyear.md) — Identifier for the week of the year unit.
- [`Calendar.Component.weekOfMonth`](component/weekofmonth.md) — Identifier for the week of the month calendar unit.
- [`Calendar.Component.weekday`](component/weekday.md) — Identifier for the weekday unit.
- [`Calendar.Component.weekdayOrdinal`](component/weekdayordinal.md) — Identifier for the weekday ordinal unit.
- [`Calendar.Component.day`](component/day.md) — Identifier for the day unit.

### Specifying Hours, Minutes, and Seconds

- [`Calendar.Component.hour`](component/hour.md) — Identifier for the hour unit.
- [`Calendar.Component.minute`](component/minute.md) — Identifier for the minute unit.
- [`Calendar.Component.second`](component/second.md) — Identifier for the second unit.
- [`Calendar.Component.nanosecond`](component/nanosecond.md) — Identifier for the nanosecond unit.

### Specifying Calendars and Time Zones

- [`Calendar.Component.calendar`](component/calendar.md) — Identifier for the calendar unit.
- [`Calendar.Component.timeZone`](component/timezone.md) — Identifier for the time zone unit.

### Enumeration Cases

- [`Calendar.Component.dayOfYear`](component/dayofyear.md)
- [`Calendar.Component.isLeapMonth`](component/isleapmonth.md)
- [`Calendar.Component.isRepeatedDay`](component/isrepeatedday.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Extracting Components

- [`date(_:matchesComponents:)`](date(__matchescomponents_)~dae327.md) — Determines if the date has all of the specified date components.
- [`component(_:from:)`](component(__from_)~0275d3.md) — Returns the value for one component of a date.
- [`dateComponents(_:from:)`](datecomponents(__from_)~cc8f95.md) — Returns all the date components of a date, using the calendar time zone.
- [`dateComponents(_:from:to:)`](datecomponents(__from_to_)-2kcg~ac8591.md) — Returns the difference between two dates.
- [`dateComponents(_:from:to:)`](datecomponents(__from_to_)-5g20t~a8d9dd.md) — Returns the difference between two dates specified as `DateComponents`.
- [`dateComponents(in:from:)`](datecomponents(in_from_)~8689a4.md) — Returns all the date components of a date, as if in a given time zone (instead of the `Calendar` time zone).
