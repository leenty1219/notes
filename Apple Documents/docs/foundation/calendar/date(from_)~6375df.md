---
title: "date(from:)"
path: /documentation/foundation/calendar/date(from:)
url: https://developer.apple.com/documentation/foundation/calendar/date(from:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# date(from:)

*Instance Method*

Returns a date created from the specified components.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func date(from components: DateComponents) -> Date?
```

## Parameters

- `components`: Used as input to the search algorithm for finding a corresponding date.

## Return Value

A new `Date`, or nil if a date could not be found which matches the components.

## See Also

### Calculating Dates from Components

- [`date(byAdding:to:wrappingComponents:)`](date(byadding_to_wrappingcomponents_)~76adc6.md) — Returns a new `Date` representing the date calculated by adding components to a given date.
- [`date(byAdding:value:to:wrappingComponents:)`](date(byadding_value_to_wrappingcomponents_)~6c6229.md) — Returns a new `Date` representing the date calculated by adding an amount of a specific component to a given date.
- [`date(bySetting:value:of:)`](date(bysetting_value_of_)~81ec1e.md) — Returns a new `Date` representing the date calculated by setting a specific component to a given time, and trying to keep lower components the same.  If the component already has that value, this may result in a date which is the same as...
- [`date(bySettingHour:minute:second:of:matchingPolicy:repeatedTimePolicy:direction:)`](date(bysettinghour_minute_second_of_matchingpolicy_repeatedtimepolicy_direction_)~4afb24.md) — Returns a new `Date` representing the date calculated by setting hour, minute, and second to a given time on a specified `Date`.
