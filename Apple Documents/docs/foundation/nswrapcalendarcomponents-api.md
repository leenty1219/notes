---
title: "NSWrapCalendarComponents"
path: /documentation/foundation/nswrapcalendarcomponents-api
url: https://developer.apple.com/documentation/foundation/nswrapcalendarcomponents-api
kind: collectionGroup
module: Foundation
---

# NSWrapCalendarComponents

*API Collection*

A legacy constant used to control overflow in date calculations.

## Overview

> **Deprecated**
>
>  Use [`wrapComponents`](nscalendar/options/wrapcomponents.md) instead.

## Topics

### Constants

- [`NSWrapCalendarComponents`](nswrapcalendarcomponents.md) — Specifies that the components specified for an `NSDateComponents` object should be incremented and wrap around to zero/one on overflow, but should not cause higher units to be incremented. *(deprecated)*

## See Also

### Scanning Dates

- [`startOfDay(for:)`](nscalendar/startofday(for_)~086336.md) — Returns the first moment of a given date as a date instance.
- [`enumerateDates(startingAfter:matching:options:using:)`](nscalendar/enumeratedates(startingafter_matching_options_using_)~60b815.md) — Computes the dates that match (or most closely match) a given set of components, and calls the block once for each of them, until the enumeration is stopped.
- [`nextDate(after:matching:options:)`](nscalendar/nextdate(after_matching_options_)~65c8c0.md) — Returns the next date after a given date matching the given components.
- [`nextDate(after:matchingHour:minute:second:options:)`](nscalendar/nextdate(after_matchinghour_minute_second_options_)~eedbb4.md) — Returns the next date after a given date that matches the given hour, minute, and second, component values.
- [`nextDate(after:matching:value:options:)`](nscalendar/nextdate(after_matching_value_options_)~b63ded.md) — Returns the next date after a given date matching the given calendar unit value.
- [`NSCalendar.Options`](nscalendar/options.md) — The options for arithmetic operations involving calendars.
