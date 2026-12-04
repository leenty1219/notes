---
title: "EKRecurrenceRule"
path: /documentation/eventkit/ekrecurrencerule
url: https://developer.apple.com/documentation/eventkit/ekrecurrencerule
kind: class
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# EKRecurrenceRule

*Class*

A class that describes the pattern for a recurring event.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
class EKRecurrenceRule
```

## Mentioned in

- [Creating a recurring event](creating-a-recurring-event.md)

## Overview

After you create a recurrence rule, assign it to an event with the method of [`EKEvent`](ekevent.md).

Recurrence rules can have an end, represented by an [`EKRecurrenceEnd`](ekrecurrenceend.md) object. The end can be based on a specific date or a maximum number of occurrences.

> **Note**
>
>  It is currently not possible to directly modify an `EKRecurrenceRule` or any of its properties. This functionality is achieved by creating a new `EKRecurrenceRule` and setting an event or reminder to use the newly created rule.

## Topics

### Creating a Basic Recurrence Rule

- [`EKSpan`](ekspan.md) — An object that indicates whether modifications should apply to a single event or all future events of a recurring event.
- [`init(recurrenceWith:interval:end:)`](ekrecurrencerule/init(recurrencewith_interval_end_)~fb479d.md) — Initializes and returns a simple recurrence rule with a given frequency, interval, and end.

### Creating a Complex Recurrence Rule

- [`init(recurrenceWith:interval:daysOfTheWeek:daysOfTheMonth:monthsOfTheYear:weeksOfTheYear:daysOfTheYear:setPositions:end:)`](ekrecurrencerule/init(recurrencewith_interval_daysoftheweek_daysofthemonth_monthsoftheyear_weeksoftheyear_daysoftheyear_setpositions_end_~4d4a2e.md) — Initializes and returns a recurrence rule with a given frequency and additional scheduling information.

### Accessing Recurrence Rule Properties

- [`EKRecurrenceFrequency`](ekrecurrencefrequency.md) — The frequency for recurrence rules.
- [`calendarIdentifier`](ekrecurrencerule/calendaridentifier.md) — The identifier for the recurrence rule’s calendar.
- [`recurrenceEnd`](ekrecurrencerule/recurrenceend.md) — Indicates when the recurrence rule ends.
- [`frequency`](ekrecurrencerule/frequency.md) — The frequency of the recurrence rule.
- [`interval`](ekrecurrencerule/interval.md) — Specifies how often the recurrence rule repeats over the unit of time indicated by its frequency.
- [`firstDayOfTheWeek`](ekrecurrencerule/firstdayoftheweek.md) — Indicates which day of the week the recurrence rule treats as the first day of the week.
- [`daysOfTheWeek`](ekrecurrencerule/daysoftheweek.md) — The days of the week associated with the recurrence rule, as an array of [`EKRecurrenceDayOfWeek`](ekrecurrencedayofweek.md) objects.
- [`daysOfTheMonth`](ekrecurrencerule/daysofthemonth.md) — The days of the month associated with the recurrence rule, as an array of `NSNumber` objects.
- [`daysOfTheYear`](ekrecurrencerule/daysoftheyear.md) — The days of the year associated with the recurrence rule, as an array of `NSNumber` objects.
- [`weeksOfTheYear`](ekrecurrencerule/weeksoftheyear.md) — The weeks of the year associated with the recurrence rule, as an array of `NSNumber` objects.
- [`monthsOfTheYear`](ekrecurrencerule/monthsoftheyear.md) — The months of the year associated with the recurrence rule, as an array of `NSNumber` objects.
- [`setPositions`](ekrecurrencerule/setpositions.md) — An array of ordinal numbers that filters which recurrences to include in the recurrence rule’s frequency.
- [`EK_LOSE_FRACTIONAL_SECONDS_DO_NOT_USE()`](ek_lose_fractional_seconds_do_not_use().md) — A deprecated function. *(deprecated)*

### Initializers

- [`init(recurrenceWithFrequency:interval:daysOfTheWeek:daysOfTheMonth:monthsOfTheYear:weeksOfTheYear:daysOfTheYear:setPositions:end:)`](ekrecurrencerule/init(recurrencewithfrequency_interval_daysoftheweek_daysofthemonth_monthsoftheyear_weeksoftheyear_daysoftheyear_setposit~3a3da5.md)
- [`init(recurrenceWithFrequency:interval:end:)`](ekrecurrencerule/init(recurrencewithfrequency_interval_end_)~491c6a.md)

## Relationships

### Inherits From

- [`EKObject`](ekobject.md) — An abstract superclass for all EventKit classes that have persistent instances.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Recurrence

- [Creating a recurring event](creating-a-recurring-event.md) — Set up an event or reminder that repeats.
- [`EKRecurrenceDayOfWeek`](ekrecurrencedayofweek.md) — A class that represents the day of the week.
- [`EKRecurrenceEnd`](ekrecurrenceend.md) — A class that defines the end of a recurrence rule.
