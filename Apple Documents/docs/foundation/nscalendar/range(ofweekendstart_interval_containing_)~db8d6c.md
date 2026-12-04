---
title: "range(ofWeekendStart:interval:containing:)"
path: /documentation/foundation/nscalendar/range(ofweekendstart:interval:containing:)
url: https://developer.apple.com/documentation/foundation/nscalendar/range(ofweekendstart:interval:containing:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# range(ofWeekendStart:interval:containing:)

*Instance Method*

Returns whether a given date falls within a weekend period, and if so, returns by reference the start date and time interval of the weekend range.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func range(ofWeekendStart datep: AutoreleasingUnsafeMutablePointer<NSDate?>?, interval tip: UnsafeMutablePointer<TimeInterval>?, containing date: Date) -> Bool
```

## Parameters

- `datep`: Upon return, contains the starting date of the next weekend period.
- `tip`: Upon return, contains the time interval of the next weekend period.
- `date`: The date to use to perform the calculation.

## Return Value

[`true`](../../swift/true.md) if the given date falls within a weekend period, otherwise [`false`](../../swift/false.md).

## Discussion

Note that a particular calendar day may not necessarily fall entirely within a weekend period, as weekends can start in the middle of a day in some calendars and locales.

## See Also

### Getting Calendar Information

- [`calendarIdentifier`](calendaridentifier.md) — An identifier for the calendar.
- [`firstWeekday`](firstweekday.md) — The index of the first weekday of the receiver.
- [`locale`](locale.md) — The locale of the receiver.
- [`timeZone`](timezone.md) — The time zone for the calendar.
- [`maximumRange(of:)`](maximumrange(of_)~74fc5a.md) — Returns the maximum range limits of the values that a given unit can take on.
- [`minimumRange(of:)`](minimumrange(of_)~cdf6cc.md) — Returns the minimum range limits of the values that a given unit can take on.
- [`minimumDaysInFirstWeek`](minimumdaysinfirstweek.md) — The minimum number of days in the first week of the receiver.
- [`ordinality(of:in:for:)`](ordinality(of_in_for_)~887df6.md) — Returns, for a given absolute time, the ordinal number of a smaller calendar unit (such as a day) within a specified larger calendar unit (such as a week).
- [`range(of:in:for:)`](range(of_in_for_)~4b3c67.md) — Returns the range of absolute time values that a smaller calendar unit (such as a day) can take on in a larger calendar unit (such as a month) that includes a specified absolute time.
- [`range(of:start:interval:for:)`](range(of_start_interval_for_)~db2268.md) — Returns by reference the starting time and duration of a given calendar unit that contains a given date.
- [`NSCalendar.Unit`](unit.md) — Calendrical units such as year, month, day and hour.
