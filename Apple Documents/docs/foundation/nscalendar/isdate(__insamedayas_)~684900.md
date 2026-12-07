---
title: "isDate(_:inSameDayAs:)"
path: /documentation/foundation/nscalendar/isdate(_:insamedayas:)
url: https://developer.apple.com/documentation/foundation/nscalendar/isdate(_:insamedayas:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isDate(_:inSameDayAs:)

*Instance Method*

Indicates whether two dates are in the same day.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isDate(_ date1: Date, inSameDayAs date2: Date) -> Bool
```

## Parameters

- `date1`: The first date to compare.
- `date2`: The second date to compare.

## Return Value

[`true`](../../swift/true.md) if both dates are within the same day, otherwise [`false`](../../swift/false.md).

## See Also

### Comparing Dates

- [`compare(_:to:toUnitGranularity:)`](compare(__to_tounitgranularity_)~9d0021.md) — Indicates the ordering of two given dates based on their components down to a given unit granularity.
- [`isDate(_:equalTo:toUnitGranularity:)`](isdate(__equalto_tounitgranularity_)~2ff7fd.md) — Indicates whether two dates are equal to a given unit of granularity.
- [`isDateInToday(_:)`](isdateintoday(__)~b9ef78.md) — Indicates whether the given date is in “today.”
- [`isDateInTomorrow(_:)`](isdateintomorrow(__)~18aafd.md) — Indicates whether the given date is in “tomorrow.”
- [`isDateInWeekend(_:)`](isdateinweekend(__)~6a5446.md) — Indicates whether a given date falls within a weekend period, as defined by the calendar and the calendar’s locale.
- [`isDateInYesterday(_:)`](isdateinyesterday(__)~32b1b6.md) — Indicates whether the given date is in “yesterday.”
