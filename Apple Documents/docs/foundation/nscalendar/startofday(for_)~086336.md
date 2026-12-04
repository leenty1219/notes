---
title: "startOfDay(for:)"
path: /documentation/foundation/nscalendar/startofday(for:)
url: https://developer.apple.com/documentation/foundation/nscalendar/startofday(for:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# startOfDay(for:)

*Instance Method*

Returns the first moment of a given date as a date instance.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func startOfDay(for date: Date) -> Date
```

## Parameters

- `date`: The date for which to perform the calculation.

## Return Value

An `NSDate` instance representing the first moment date of the given date.

## Discussion

For example, passing `[NSDate date]` for the `date` parameter would give you the start of “today.”

### Special Considerations

If there were two midnights, this method returns the first. If there was none, it returns the first moment that did exist.

## See Also

### Scanning Dates

- [`enumerateDates(startingAfter:matching:options:using:)`](enumeratedates(startingafter_matching_options_using_)~60b815.md) — Computes the dates that match (or most closely match) a given set of components, and calls the block once for each of them, until the enumeration is stopped.
- [`nextDate(after:matching:options:)`](nextdate(after_matching_options_)~65c8c0.md) — Returns the next date after a given date matching the given components.
- [`nextDate(after:matchingHour:minute:second:options:)`](nextdate(after_matchinghour_minute_second_options_)~eedbb4.md) — Returns the next date after a given date that matches the given hour, minute, and second, component values.
- [`nextDate(after:matching:value:options:)`](nextdate(after_matching_value_options_)~b63ded.md) — Returns the next date after a given date matching the given calendar unit value.
- [`NSCalendar.Options`](options.md) — The options for arithmetic operations involving calendars.
- [NSWrapCalendarComponents](../nswrapcalendarcomponents-api.md) — A legacy constant used to control overflow in date calculations.
