---
title: "dateComponents(_:from:to:)"
path: /documentation/foundation/calendar/datecomponents(_:from:to:)-2kcg
url: https://developer.apple.com/documentation/foundation/calendar/datecomponents(_:from:to:)-2kcg
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dateComponents(_:from:to:)

*Instance Method*

Returns the difference between two dates.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func dateComponents(_ components: Set<Calendar.Component>, from start: Date, to end: Date) -> DateComponents
```

## Parameters

- `components`: Which components to compare.
- `start`: The starting date.
- `end`: The ending date.

## Return Value

The result of calculating the difference from start to end.

## See Also

### Extracting Components

- [`date(_:matchesComponents:)`](date(__matchescomponents_)~dae327.md) — Determines if the date has all of the specified date components.
- [`component(_:from:)`](component(__from_)~0275d3.md) — Returns the value for one component of a date.
- [`dateComponents(_:from:)`](datecomponents(__from_)~cc8f95.md) — Returns all the date components of a date, using the calendar time zone.
- [`dateComponents(_:from:to:)`](datecomponents(__from_to_)-5g20t~a8d9dd.md) — Returns the difference between two dates specified as `DateComponents`.
- [`dateComponents(in:from:)`](datecomponents(in_from_)~8689a4.md) — Returns all the date components of a date, as if in a given time zone (instead of the `Calendar` time zone).
- [`Calendar.Component`](component.md) — An enumeration for the various components of a calendar date.
