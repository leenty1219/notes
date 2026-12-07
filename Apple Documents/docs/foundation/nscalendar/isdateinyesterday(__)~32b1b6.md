---
title: "isDateInYesterday(_:)"
path: /documentation/foundation/nscalendar/isdateinyesterday(_:)
url: https://developer.apple.com/documentation/foundation/nscalendar/isdateinyesterday(_:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isDateInYesterday(_:)

*Instance Method*

Indicates whether the given date is in “yesterday.”

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isDateInYesterday(_ date: Date) -> Bool
```

## Parameters

- `date`: The date for which to perform the calculation.

## Return Value

[`true`](../../swift/true.md) if the given date is in “yesterday,” otherwise [`false`](../../swift/false.md).

## See Also

### Comparing Dates

- [`compare(_:to:toUnitGranularity:)`](compare(__to_tounitgranularity_)~9d0021.md) — Indicates the ordering of two given dates based on their components down to a given unit granularity.
- [`isDate(_:equalTo:toUnitGranularity:)`](isdate(__equalto_tounitgranularity_)~2ff7fd.md) — Indicates whether two dates are equal to a given unit of granularity.
- [`isDate(_:inSameDayAs:)`](isdate(__insamedayas_)~684900.md) — Indicates whether two dates are in the same day.
- [`isDateInToday(_:)`](isdateintoday(__)~b9ef78.md) — Indicates whether the given date is in “today.”
- [`isDateInTomorrow(_:)`](isdateintomorrow(__)~18aafd.md) — Indicates whether the given date is in “tomorrow.”
- [`isDateInWeekend(_:)`](isdateinweekend(__)~6a5446.md) — Indicates whether a given date falls within a weekend period, as defined by the calendar and the calendar’s locale.
