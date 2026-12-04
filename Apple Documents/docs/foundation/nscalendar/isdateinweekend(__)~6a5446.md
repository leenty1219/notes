---
title: "isDateInWeekend(_:)"
path: /documentation/foundation/nscalendar/isdateinweekend(_:)
url: https://developer.apple.com/documentation/foundation/nscalendar/isdateinweekend(_:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isDateInWeekend(_:)

*Instance Method*

Indicates whether a given date falls within a weekend period, as defined by the calendar and the calendar’s locale.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isDateInWeekend(_ date: Date) -> Bool
```

## Parameters

- `date`: The date for which to perform the calculation.

## Return Value

[`true`](../../swift/true.md) if the given date is within a weekend period, otherwise [`false`](../../swift/false.md).

## Discussion

If the date does fall within a weekend, you can use the [`range(ofWeekendStart:interval:containing:)`](range(ofweekendstart_interval_containing_)~db8d6c.md) method to determine the start date of that weekend period. Otherwise, you can use the [`nextWeekendStart(_:interval:options:after:)`](nextweekendstart(__interval_options_after_)~deaace.md) method to determine the start date of the next or previous weekend.

## See Also

### Comparing Dates

- [`compare(_:to:toUnitGranularity:)`](compare(__to_tounitgranularity_)~9d0021.md) — Indicates the ordering of two given dates based on their components down to a given unit granularity.
- [`isDate(_:equalTo:toUnitGranularity:)`](isdate(__equalto_tounitgranularity_)~2ff7fd.md) — Indicates whether two dates are equal to a given unit of granularity.
- [`isDate(_:inSameDayAs:)`](isdate(__insamedayas_)~684900.md) — Indicates whether two dates are in the same day.
- [`isDateInToday(_:)`](isdateintoday(__)~b9ef78.md) — Indicates whether the given date is in “today.”
- [`isDateInTomorrow(_:)`](isdateintomorrow(__)~18aafd.md) — Indicates whether the given date is in “tomorrow.”
- [`isDateInYesterday(_:)`](isdateinyesterday(__)~32b1b6.md) — Indicates whether the given date is in “yesterday.”
