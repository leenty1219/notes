---
title: "dateComponents(_:from:)"
path: /documentation/foundation/calendar/datecomponents(_:from:)
url: https://developer.apple.com/documentation/foundation/calendar/datecomponents(_:from:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dateComponents(_:from:)

*Instance Method*

Returns all the date components of a date, using the calendar time zone.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func dateComponents(_ components: Set<Calendar.Component>, from date: Date) -> DateComponents
```

## Parameters

- `components`: The components to return.
- `date`: The `Date` to use.

## Return Value

The date components of the specified date.

## Discussion

> **Note**
>
>  If you want “date information in a given time zone” in order to display it, you should use `DateFormatter` to format the date.

## See Also

### Extracting Components

- [`date(_:matchesComponents:)`](date(__matchescomponents_)~dae327.md) — Determines if the date has all of the specified date components.
- [`component(_:from:)`](component(__from_)~0275d3.md) — Returns the value for one component of a date.
- [`dateComponents(_:from:to:)`](datecomponents(__from_to_)-2kcg~ac8591.md) — Returns the difference between two dates.
- [`dateComponents(_:from:to:)`](datecomponents(__from_to_)-5g20t~a8d9dd.md) — Returns the difference between two dates specified as `DateComponents`.
- [`dateComponents(in:from:)`](datecomponents(in_from_)~8689a4.md) — Returns all the date components of a date, as if in a given time zone (instead of the `Calendar` time zone).
- [`Calendar.Component`](component.md) — An enumeration for the various components of a calendar date.
