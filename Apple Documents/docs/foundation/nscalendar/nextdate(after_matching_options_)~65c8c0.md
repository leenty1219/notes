---
title: "nextDate(after:matching:options:)"
path: /documentation/foundation/nscalendar/nextdate(after:matching:options:)
url: https://developer.apple.com/documentation/foundation/nscalendar/nextdate(after:matching:options:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# nextDate(after:matching:options:)

*Instance Method*

Returns the next date after a given date matching the given components.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func nextDate(after date: Date, matching comps: DateComponents, options: NSCalendar.Options = []) -> Date?
```

## Parameters

- `date`: The date for which to perform the calculation.
- `comps`: The date components to match.
- `options`: Options for the calculation. For possible values, see [`NSCalendar.Options`](options.md).

## Return Value

A new `NSDate` object.

## Discussion

To compute a sequence of dates, use the [`enumerateDates(startingAfter:matching:options:using:)`](enumeratedates(startingafter_matching_options_using_)~60b815.md) method instead of calling this method in a loop with the previous loop iteration’s result.

## See Also

### Scanning Dates

- [`startOfDay(for:)`](startofday(for_)~086336.md) — Returns the first moment of a given date as a date instance.
- [`enumerateDates(startingAfter:matching:options:using:)`](enumeratedates(startingafter_matching_options_using_)~60b815.md) — Computes the dates that match (or most closely match) a given set of components, and calls the block once for each of them, until the enumeration is stopped.
- [`nextDate(after:matchingHour:minute:second:options:)`](nextdate(after_matchinghour_minute_second_options_)~eedbb4.md) — Returns the next date after a given date that matches the given hour, minute, and second, component values.
- [`nextDate(after:matching:value:options:)`](nextdate(after_matching_value_options_)~b63ded.md) — Returns the next date after a given date matching the given calendar unit value.
- [`NSCalendar.Options`](options.md) — The options for arithmetic operations involving calendars.
- [NSWrapCalendarComponents](../nswrapcalendarcomponents-api.md) — A legacy constant used to control overflow in date calculations.
