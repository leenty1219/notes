---
title: "isDate(_:inSameDayAs:)"
path: /documentation/foundation/calendar/isdate(_:insamedayas:)
url: https://developer.apple.com/documentation/foundation/calendar/isdate(_:insamedayas:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isDate(_:inSameDayAs:)

*Instance Method*

Returns a Boolean value indicating whether a date is within the same day as another date.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isDate(_ date1: Date, inSameDayAs date2: Date) -> Bool
```

## Parameters

- `date1`: A date to check for containment.
- `date2`: A date to check for containment.

## Return Value

`true` if `date1` and `date2` are in the same day, as defined by the calendar and calendar’s locale; otherwise, `false`.

## See Also

### Comparing Dates

- [`compare(_:to:toGranularity:)`](compare(__to_togranularity_)~69536b.md) — Compares two dates down to the specified component.
- [`isDate(_:equalTo:toGranularity:)`](isdate(__equalto_togranularity_)~6e62e6.md) — Returns a Boolean value indicating whether two dates are equal down to the specified component.
- [`isDateInToday(_:)`](isdateintoday(__)~b9ef78.md) — Returns a Boolean value indicating whether the given date is within today.
- [`isDateInTomorrow(_:)`](isdateintomorrow(__)~18aafd.md) — Returns a Boolean value indicating whether the given date is within tomorrow.
- [`isDateInYesterday(_:)`](isdateinyesterday(__)~32b1b6.md) — Returns a Boolean value indicating whether the given date is within yesterday.
- [`isDateInWeekend(_:)`](isdateinweekend(__)~6a5446.md) — Returns a Boolean value indicating whether the given date is within a weekend period.
