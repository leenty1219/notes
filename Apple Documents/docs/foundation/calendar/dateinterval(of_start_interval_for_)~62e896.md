---
title: "dateInterval(of:start:interval:for:)"
path: /documentation/foundation/calendar/dateinterval(of:start:interval:for:)
url: https://developer.apple.com/documentation/foundation/calendar/dateinterval(of:start:interval:for:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dateInterval(of:start:interval:for:)

*Instance Method*

Returns, via two inout parameters, the starting time and duration of a given calendar component that contains a given date.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func dateInterval(of component: Calendar.Component, start: inout Date, interval: inout TimeInterval, for date: Date) -> Bool
```

## Parameters

- `component`: A calendar component.
- `start`: Upon return, the starting time of the calendar component that contains the date.
- `interval`: Upon return, the duration of the calendar component that contains the date.
- `date`: The specified date.

## Return Value

`true` if the starting time and duration of a component could be calculated; otherwise, `false`.

## See Also

### Calculating Intervals

- [`dateInterval(of:for:)`](dateinterval(of_for_)~fe7fdc.md) — Returns the starting time and duration of a given calendar component that contains a given date.
- [`dateIntervalOfWeekend(containing:)`](dateintervalofweekend(containing_)~bda4d5.md) — Returns a `DateInterval` of the weekend contained by the given date, or `nil` if the date is not in a weekend.
- [`dateIntervalOfWeekend(containing:start:interval:)`](dateintervalofweekend(containing_start_interval_)~ca87fe.md) — Find the range of the weekend around the given date, returned via two by-reference parameters.
- [`nextWeekend(startingAfter:direction:)`](nextweekend(startingafter_direction_)~e0717e.md) — Returns a `DateInterval` of the next weekend, which starts strictly after the given date.
- [`nextWeekend(startingAfter:start:interval:direction:)`](nextweekend(startingafter_start_interval_direction_)~62d84e.md) — Returns the range of the next weekend via two inout parameters. The weekend starts strictly after the given date.
- [`Calendar.SearchDirection`](searchdirection.md) — The direction in time to search.
