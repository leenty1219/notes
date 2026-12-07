---
title: "nextWeekend(startingAfter:direction:)"
path: /documentation/foundation/calendar/nextweekend(startingafter:direction:)
url: https://developer.apple.com/documentation/foundation/calendar/nextweekend(startingafter:direction:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# nextWeekend(startingAfter:direction:)

*Instance Method*

Returns a `DateInterval` of the next weekend, which starts strictly after the given date.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func nextWeekend(startingAfter date: Date, direction: Calendar.SearchDirection = .forward) -> DateInterval?
```

## Parameters

- `date`: The date at which to begin the search.
- `direction`: Which direction in time to search. The default value is `.forward`.

## Return Value

A `DateInterval`, or `nil` if weekends do not exist in the specific calendar or locale.

## Discussion

If `direction` is `.backward`, then finds the previous weekend range strictly before the given date.

Note that a given entire day within a calendar is not necessarily all in a weekend or not; weekends can start in the middle of a day in some calendars and locales.

## See Also

### Calculating Intervals

- [`dateInterval(of:for:)`](dateinterval(of_for_)~fe7fdc.md) — Returns the starting time and duration of a given calendar component that contains a given date.
- [`dateInterval(of:start:interval:for:)`](dateinterval(of_start_interval_for_)~62e896.md) — Returns, via two inout parameters, the starting time and duration of a given calendar component that contains a given date.
- [`dateIntervalOfWeekend(containing:)`](dateintervalofweekend(containing_)~bda4d5.md) — Returns a `DateInterval` of the weekend contained by the given date, or `nil` if the date is not in a weekend.
- [`dateIntervalOfWeekend(containing:start:interval:)`](dateintervalofweekend(containing_start_interval_)~ca87fe.md) — Find the range of the weekend around the given date, returned via two by-reference parameters.
- [`nextWeekend(startingAfter:start:interval:direction:)`](nextweekend(startingafter_start_interval_direction_)~62d84e.md) — Returns the range of the next weekend via two inout parameters. The weekend starts strictly after the given date.
- [`Calendar.SearchDirection`](searchdirection.md) — The direction in time to search.
