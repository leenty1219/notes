---
title: "Calendar.RecurrenceRule"
path: /documentation/foundation/calendar/recurrencerule
url: https://developer.apple.com/documentation/foundation/calendar/recurrencerule
kind: struct
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# Calendar.RecurrenceRule

*Structure*

A rule which specifies how often an event should repeat in the future

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
struct RecurrenceRule
```

## Topics

### Type Aliases

- [`Calendar.RecurrenceRule.Specification`](recurrencerule/specification.md)
- [`Calendar.RecurrenceRule.UnwrappedType`](recurrencerule/unwrappedtype.md)
- [`Calendar.RecurrenceRule.ValueType`](recurrencerule/valuetype.md)

### Initializers

- [`init(calendar:frequency:interval:end:matchingPolicy:repeatedTimePolicy:months:daysOfTheYear:daysOfTheMonth:weeks:weekdays:hours:minutes:seconds:setPositions:)`](recurrencerule/init(calendar_frequency_interval_end_matchingpolicy_repeatedtimepolicy_months_daysoftheyear_daysofthemonth_weeks_weekday~ae109f.md)

### Type Properties

- [`defaultResolverSpecification`](recurrencerule/defaultresolverspecification.md)

### Structures

- [`Calendar.RecurrenceRule.End`](recurrencerule/end-swift.struct.md) — When a recurring event stops recurring.
- [`Calendar.RecurrenceRule.Month`](recurrencerule/month.md) — Uniquely identifies a month in any calendar system.

### Instance Properties

- [`calendar`](recurrencerule/calendar.md) — The calendar in which the recurrence occurs
- [`daysOfTheMonth`](recurrencerule/daysofthemonth.md) — On which days in the month the event should occur
- [`daysOfTheYear`](recurrencerule/daysoftheyear.md) — On which days of the year the event may occur.
- [`end`](recurrencerule/end-swift.property.md) — For how long the event repeats
- [`frequency`](recurrencerule/frequency-swift.property.md) — How often the event repeats
- [`hours`](recurrencerule/hours.md) — On which hours of a 24-hour day the event should repeat.
- [`interval`](recurrencerule/interval.md) — At what interval to repeat
- [`matchingPolicy`](recurrencerule/matchingpolicy.md) — What to do when a recurrence is not a valid date
- [`minutes`](recurrencerule/minutes.md) — On which minutes of the hour the event should repeat. Accepts values between 0 and 59
- [`months`](recurrencerule/months.md) — On which months the event should occur.
- [`repeatedTimePolicy`](recurrencerule/repeatedtimepolicy.md) — What to do when there are multiple recurrences occurring at the same time of the day but in different time zones due to a daylight saving transition.
- [`seconds`](recurrencerule/seconds.md) — On which seconds of the minute the event should repeat. Valid values between 0 and 60
- [`setPositions`](recurrencerule/setpositions.md) — Which occurrences within every interval should be returned
- [`weekdays`](recurrencerule/weekdays.md) — On which days of the week the event should occur
- [`weeks`](recurrencerule/weeks.md) — On which weeks of the year the event should occur.

### Instance Methods

- [`recurrences(of:in:)`](recurrencerule/recurrences(of_in_)-4y30t~61118b.md) — Find recurrences of the given date
- [`recurrences(of:in:)`](recurrencerule/recurrences(of_in_)-7b1ww~6c5e73.md) — Find recurrences of the given date
- [`recurrences(of:in:)`](recurrencerule/recurrences(of_in_)-7k3ha~026ae8.md) — Find recurrences of the given date
- [`recurrences(of:in:)`](recurrencerule/recurrences(of_in_)-8l967~c801fb.md) — Find recurrences of the given date
- [`recurrences(of:in:)`](recurrencerule/recurrences(of_in_)-9qfbm~0f4be6.md) — Find recurrences of the given date

### Type Methods

- [`daily(calendar:interval:end:matchingPolicy:repeatedTimePolicy:months:daysOfTheMonth:weekdays:hours:minutes:seconds:setPositions:)`](recurrencerule/daily(calendar_interval_end_matchingpolicy_repeatedtimepolicy_months_daysofthemonth_weekdays_hours_minutes_seconds_setpo~c7d91a.md) — A recurrence that repeats every `interval` days
- [`hourly(calendar:interval:end:matchingPolicy:repeatedTimePolicy:months:daysOfTheYear:daysOfTheMonth:weekdays:hours:minutes:seconds:setPositions:)`](recurrencerule/hourly(calendar_interval_end_matchingpolicy_repeatedtimepolicy_months_daysoftheyear_daysofthemonth_weekdays_hours_minute~ed0d49.md) — A recurrence that repeats every `interval` hours
- [`minutely(calendar:interval:end:matchingPolicy:repeatedTimePolicy:months:daysOfTheYear:daysOfTheMonth:weekdays:hours:minutes:seconds:setPositions:)`](recurrencerule/minutely(calendar_interval_end_matchingpolicy_repeatedtimepolicy_months_daysoftheyear_daysofthemonth_weekdays_hours_minu~67f289.md) — A recurrence that repeats every `interval` minutes
- [`monthly(calendar:interval:end:matchingPolicy:repeatedTimePolicy:months:daysOfTheMonth:weekdays:hours:minutes:seconds:setPositions:)`](recurrencerule/monthly(calendar_interval_end_matchingpolicy_repeatedtimepolicy_months_daysofthemonth_weekdays_hours_minutes_seconds_set~559fe1.md) — A recurrence that repeats every `interval` months
- [`weekly(calendar:interval:end:matchingPolicy:repeatedTimePolicy:months:weekdays:hours:minutes:seconds:setPositions:)`](recurrencerule/weekly(calendar_interval_end_matchingpolicy_repeatedtimepolicy_months_weekdays_hours_minutes_seconds_setpositions_)~d34d3d.md) — A recurrence that repeats every `interval` weeks
- [`yearly(calendar:interval:end:matchingPolicy:repeatedTimePolicy:months:daysOfTheYear:daysOfTheMonth:weeks:weekdays:hours:minutes:seconds:setPositions:)`](recurrencerule/yearly(calendar_interval_end_matchingpolicy_repeatedtimepolicy_months_daysoftheyear_daysofthemonth_weeks_weekdays_hours_~f9c376.md) — A recurrence that repeats every `interval` years

### Enumerations

- [`Calendar.RecurrenceRule.Frequency`](recurrencerule/frequency-swift.enum.md) — How often a recurring event repeats
- [`Calendar.RecurrenceRule.Weekday`](recurrencerule/weekday.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`IntentValueConvertible`](../../appintents/intentvalueconvertible.md) — A protocol that allows the system to use types to as app intent parameters or properties.
- [`IntentValueExpressing`](../../appintents/intentvalueexpressing.md) — A protocol for types that can create intent value expressions.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
