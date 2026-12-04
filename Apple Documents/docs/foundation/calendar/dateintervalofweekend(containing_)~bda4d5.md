---
title: "dateIntervalOfWeekend(containing:)"
path: /documentation/foundation/calendar/dateintervalofweekend(containing:)
url: https://developer.apple.com/documentation/foundation/calendar/dateintervalofweekend(containing:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# dateIntervalOfWeekend(containing:)

*Instance Method*

Returns a `DateInterval` of the weekend contained by the given date, or `nil` if the date is not in a weekend.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func dateIntervalOfWeekend(containing date: Date) -> DateInterval?
```

## Parameters

- `date`: The date contained in the weekend.

## Return Value

A `DateInterval`, or `nil` if the date is not in a weekend.

## See Also

### Calculating Intervals

- [`dateInterval(of:for:)`](dateinterval(of_for_)~fe7fdc.md) — Returns the starting time and duration of a given calendar component that contains a given date.
- [`dateInterval(of:start:interval:for:)`](dateinterval(of_start_interval_for_)~62e896.md) — Returns, via two inout parameters, the starting time and duration of a given calendar component that contains a given date.
- [`dateIntervalOfWeekend(containing:start:interval:)`](dateintervalofweekend(containing_start_interval_)~ca87fe.md) — Find the range of the weekend around the given date, returned via two by-reference parameters.
- [`nextWeekend(startingAfter:direction:)`](nextweekend(startingafter_direction_)~e0717e.md) — Returns a `DateInterval` of the next weekend, which starts strictly after the given date.
- [`nextWeekend(startingAfter:start:interval:direction:)`](nextweekend(startingafter_start_interval_direction_)~62d84e.md) — Returns the range of the next weekend via two inout parameters. The weekend starts strictly after the given date.
- [`Calendar.SearchDirection`](searchdirection.md) — The direction in time to search.
