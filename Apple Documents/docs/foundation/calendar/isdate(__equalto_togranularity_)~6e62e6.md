---
title: "isDate(_:equalTo:toGranularity:)"
path: /documentation/foundation/calendar/isdate(_:equalto:togranularity:)
url: https://developer.apple.com/documentation/foundation/calendar/isdate(_:equalto:togranularity:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isDate(_:equalTo:toGranularity:)

*Instance Method*

Returns a Boolean value indicating whether two dates are equal down to the specified component.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isDate(_ date1: Date, equalTo date2: Date, toGranularity component: Calendar.Component) -> Bool
```

## Parameters

- `date1`: A date to compare.
- `date2`: A date to compare.
- `component`: A granularity to compare. For example, pass `.hour` to check if two dates are in the same hour.

## Return Value

`true` if the two dates are equal in the given component and all larger components; otherwise, `false`.

## See Also

### Comparing Dates

- [`compare(_:to:toGranularity:)`](compare(__to_togranularity_)~69536b.md) — Compares two dates down to the specified component.
- [`isDate(_:inSameDayAs:)`](isdate(__insamedayas_)~684900.md) — Returns a Boolean value indicating whether a date is within the same day as another date.
- [`isDateInToday(_:)`](isdateintoday(__)~b9ef78.md) — Returns a Boolean value indicating whether the given date is within today.
- [`isDateInTomorrow(_:)`](isdateintomorrow(__)~18aafd.md) — Returns a Boolean value indicating whether the given date is within tomorrow.
- [`isDateInYesterday(_:)`](isdateinyesterday(__)~32b1b6.md) — Returns a Boolean value indicating whether the given date is within yesterday.
- [`isDateInWeekend(_:)`](isdateinweekend(__)~6a5446.md) — Returns a Boolean value indicating whether the given date is within a weekend period.
