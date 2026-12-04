---
title: "weeksOfTheYear"
path: /documentation/eventkit/ekrecurrencerule/weeksoftheyear
url: https://developer.apple.com/documentation/eventkit/ekrecurrencerule/weeksoftheyear
kind: property
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# weeksOfTheYear

*Instance Property*

The weeks of the year associated with the recurrence rule, as an array of `NSNumber` objects.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var weeksOfTheYear: [NSNumber]? { get }
```

## Discussion

Values can be from `1` to `53` and from `-1` to `-53`. This property value is valid only for recurrence rules initialized with specific weeks of the year and a frequency type of [`EKRecurrenceFrequency.yearly`](../ekrecurrencefrequency/yearly.md).

Negative values indicate counting backwards from the end of the year.

## See Also

### Accessing Recurrence Rule Properties

- [`EKRecurrenceFrequency`](../ekrecurrencefrequency.md) — The frequency for recurrence rules.
- [`calendarIdentifier`](calendaridentifier.md) — The identifier for the recurrence rule’s calendar.
- [`recurrenceEnd`](recurrenceend.md) — Indicates when the recurrence rule ends.
- [`frequency`](frequency.md) — The frequency of the recurrence rule.
- [`interval`](interval.md) — Specifies how often the recurrence rule repeats over the unit of time indicated by its frequency.
- [`firstDayOfTheWeek`](firstdayoftheweek.md) — Indicates which day of the week the recurrence rule treats as the first day of the week.
- [`daysOfTheWeek`](daysoftheweek.md) — The days of the week associated with the recurrence rule, as an array of [`EKRecurrenceDayOfWeek`](../ekrecurrencedayofweek.md) objects.
- [`daysOfTheMonth`](daysofthemonth.md) — The days of the month associated with the recurrence rule, as an array of `NSNumber` objects.
- [`daysOfTheYear`](daysoftheyear.md) — The days of the year associated with the recurrence rule, as an array of `NSNumber` objects.
- [`monthsOfTheYear`](monthsoftheyear.md) — The months of the year associated with the recurrence rule, as an array of `NSNumber` objects.
- [`setPositions`](setpositions.md) — An array of ordinal numbers that filters which recurrences to include in the recurrence rule’s frequency.
- [`EK_LOSE_FRACTIONAL_SECONDS_DO_NOT_USE()`](../ek_lose_fractional_seconds_do_not_use().md) — A deprecated function. *(deprecated)*
