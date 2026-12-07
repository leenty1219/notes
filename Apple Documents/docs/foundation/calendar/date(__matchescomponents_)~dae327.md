---
title: "date(_:matchesComponents:)"
path: /documentation/foundation/calendar/date(_:matchescomponents:)
url: https://developer.apple.com/documentation/foundation/calendar/date(_:matchescomponents:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# date(_:matchesComponents:)

*Instance Method*

Determines if the date has all of the specified date components.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func date(_ date: Date, matchesComponents components: DateComponents) -> Bool
```

## Return Value

`true` if the date matches all of the components, otherwise `false`.

## Discussion

It may be useful to test the return value of `nextDate(after:matching:matchingPolicy:behavior:direction:)` to find out if the components were obeyed or if the method had to fudge the result value due to missing time (for example, a daylight saving time transition).

## See Also

### Extracting Components

- [`component(_:from:)`](component(__from_)~0275d3.md) — Returns the value for one component of a date.
- [`dateComponents(_:from:)`](datecomponents(__from_)~cc8f95.md) — Returns all the date components of a date, using the calendar time zone.
- [`dateComponents(_:from:to:)`](datecomponents(__from_to_)-2kcg~ac8591.md) — Returns the difference between two dates.
- [`dateComponents(_:from:to:)`](datecomponents(__from_to_)-5g20t~a8d9dd.md) — Returns the difference between two dates specified as `DateComponents`.
- [`dateComponents(in:from:)`](datecomponents(in_from_)~8689a4.md) — Returns all the date components of a date, as if in a given time zone (instead of the `Calendar` time zone).
- [`Calendar.Component`](component.md) — An enumeration for the various components of a calendar date.
