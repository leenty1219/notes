---
title: "EKRecurrenceFrequency"
path: /documentation/eventkit/ekrecurrencefrequency
url: https://developer.apple.com/documentation/eventkit/ekrecurrencefrequency
kind: enum
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKRecurrenceFrequency

*Enumeration*

The frequency for recurrence rules.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
enum EKRecurrenceFrequency
```

## Mentioned in

- [Creating a recurring event](creating-a-recurring-event.md)

## Topics

### Constants

- [`EKRecurrenceFrequency.daily`](ekrecurrencefrequency/daily.md) — Indicates a daily recurrence rule.
- [`EKRecurrenceFrequency.weekly`](ekrecurrencefrequency/weekly.md) — Indicates a weekly recurrence rule.
- [`EKRecurrenceFrequency.monthly`](ekrecurrencefrequency/monthly.md) — Indicates a monthly recurrence rule.
- [`EKRecurrenceFrequency.yearly`](ekrecurrencefrequency/yearly.md) — Indicates a yearly recurrence rule.

### Initializers

- [`init(rawValue:)`](ekrecurrencefrequency/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Recurrence Rule Properties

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
