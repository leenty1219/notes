---
title: "range(of:start:interval:for:)"
path: /documentation/foundation/nscalendar/range(of:start:interval:for:)
url: https://developer.apple.com/documentation/foundation/nscalendar/range(of:start:interval:for:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# range(of:start:interval:for:)

*Instance Method*

Returns by reference the starting time and duration of a given calendar unit that contains a given date.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func range(of unit: NSCalendar.Unit, start datep: AutoreleasingUnsafeMutablePointer<NSDate?>?, interval tip: UnsafeMutablePointer<TimeInterval>?, for date: Date) -> Bool
```

## Parameters

- `unit`: A calendar unit (see [`NSCalendar.Unit`](unit.md) for possible values).
- `datep`: Upon return, contains the starting time of the calendar unit `unit` that contains the date `date`
- `tip`: Upon return, contains the duration of the calendar unit `unit` that contains the date `date`
- `date`: A date.

## Return Value

[`true`](../../swift/true.md) if the starting time and duration of a unit could be calculated, otherwise [`false`](../../swift/false.md).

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
- [`range(ofWeekendStart:interval:containing:)`](range(ofweekendstart_interval_containing_)~db8d6c.md) — Returns whether a given date falls within a weekend period, and if so, returns by reference the start date and time interval of the weekend range.
- [`NSCalendar.Unit`](unit.md) — Calendrical units such as year, month, day and hour.
