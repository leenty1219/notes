---
title: "maximumRange(of:)"
path: /documentation/foundation/nscalendar/maximumrange(of:)
url: https://developer.apple.com/documentation/foundation/nscalendar/maximumrange(of:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# maximumRange(of:)

*Instance Method*

Returns the maximum range limits of the values that a given unit can take on.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func maximumRange(of unit: NSCalendar.Unit) -> NSRange
```

## Parameters

- `unit`: The unit for which the maximum range is returned.

## Return Value

The maximum range limits of the values that the unit specified by `unit` can take on in the receiver.

## Discussion

As an example, in the Gregorian calendar the maximum range of values for the Day unit is 1-31.

## See Also

### Getting Calendar Information

- [`calendarIdentifier`](calendaridentifier.md) — An identifier for the calendar.
- [`firstWeekday`](firstweekday.md) — The index of the first weekday of the receiver.
- [`locale`](locale.md) — The locale of the receiver.
- [`timeZone`](timezone.md) — The time zone for the calendar.
- [`minimumRange(of:)`](minimumrange(of_)~cdf6cc.md) — Returns the minimum range limits of the values that a given unit can take on.
- [`minimumDaysInFirstWeek`](minimumdaysinfirstweek.md) — The minimum number of days in the first week of the receiver.
- [`ordinality(of:in:for:)`](ordinality(of_in_for_)~887df6.md) — Returns, for a given absolute time, the ordinal number of a smaller calendar unit (such as a day) within a specified larger calendar unit (such as a week).
- [`range(of:in:for:)`](range(of_in_for_)~4b3c67.md) — Returns the range of absolute time values that a smaller calendar unit (such as a day) can take on in a larger calendar unit (such as a month) that includes a specified absolute time.
- [`range(of:start:interval:for:)`](range(of_start_interval_for_)~db2268.md) — Returns by reference the starting time and duration of a given calendar unit that contains a given date.
- [`range(ofWeekendStart:interval:containing:)`](range(ofweekendstart_interval_containing_)~db8d6c.md) — Returns whether a given date falls within a weekend period, and if so, returns by reference the start date and time interval of the weekend range.
- [`NSCalendar.Unit`](unit.md) — Calendrical units such as year, month, day and hour.
