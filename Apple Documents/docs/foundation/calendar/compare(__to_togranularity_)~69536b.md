---
title: "compare(_:to:toGranularity:)"
path: /documentation/foundation/calendar/compare(_:to:togranularity:)
url: https://developer.apple.com/documentation/foundation/calendar/compare(_:to:togranularity:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# compare(_:to:toGranularity:)

*Instance Method*

Compares two dates down to the specified component.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func compare(_ date1: Date, to date2: Date, toGranularity component: Calendar.Component) -> ComparisonResult
```

## Parameters

- `date1`: A date to compare.
- `date2`: A date to compare.
- `component`: A granularity to compare. For example, pass `.hour` to check if two dates are in the same hour.

## Return Value

`.orderedSame` if the two dates are equal in the given component and all larger components; otherwise, either `.orderedAscending` or `.orderedDescending`.

## See Also

### Comparing Dates

- [`isDate(_:equalTo:toGranularity:)`](isdate(__equalto_togranularity_)~6e62e6.md) — Returns a Boolean value indicating whether two dates are equal down to the specified component.
- [`isDate(_:inSameDayAs:)`](isdate(__insamedayas_)~684900.md) — Returns a Boolean value indicating whether a date is within the same day as another date.
- [`isDateInToday(_:)`](isdateintoday(__)~b9ef78.md) — Returns a Boolean value indicating whether the given date is within today.
- [`isDateInTomorrow(_:)`](isdateintomorrow(__)~18aafd.md) — Returns a Boolean value indicating whether the given date is within tomorrow.
- [`isDateInYesterday(_:)`](isdateinyesterday(__)~32b1b6.md) — Returns a Boolean value indicating whether the given date is within yesterday.
- [`isDateInWeekend(_:)`](isdateinweekend(__)~6a5446.md) — Returns a Boolean value indicating whether the given date is within a weekend period.
