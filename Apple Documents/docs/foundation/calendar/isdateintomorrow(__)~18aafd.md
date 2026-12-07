---
title: "isDateInTomorrow(_:)"
path: /documentation/foundation/calendar/isdateintomorrow(_:)
url: https://developer.apple.com/documentation/foundation/calendar/isdateintomorrow(_:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isDateInTomorrow(_:)

*Instance Method*

Returns a Boolean value indicating whether the given date is within tomorrow.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isDateInTomorrow(_ date: Date) -> Bool
```

## Parameters

- `date`: The specified date.

## Return Value

`true` if the given date is within tomorrow, as defined by the calendar and calendar’s locale; otherwise, `false`.

## See Also

### Comparing Dates

- [`compare(_:to:toGranularity:)`](compare(__to_togranularity_)~69536b.md) — Compares two dates down to the specified component.
- [`isDate(_:equalTo:toGranularity:)`](isdate(__equalto_togranularity_)~6e62e6.md) — Returns a Boolean value indicating whether two dates are equal down to the specified component.
- [`isDate(_:inSameDayAs:)`](isdate(__insamedayas_)~684900.md) — Returns a Boolean value indicating whether a date is within the same day as another date.
- [`isDateInToday(_:)`](isdateintoday(__)~b9ef78.md) — Returns a Boolean value indicating whether the given date is within today.
- [`isDateInYesterday(_:)`](isdateinyesterday(__)~32b1b6.md) — Returns a Boolean value indicating whether the given date is within yesterday.
- [`isDateInWeekend(_:)`](isdateinweekend(__)~6a5446.md) — Returns a Boolean value indicating whether the given date is within a weekend period.
