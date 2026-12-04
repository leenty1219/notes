---
title: "compare(_:to:toUnitGranularity:)"
path: /documentation/foundation/nscalendar/compare(_:to:tounitgranularity:)
url: https://developer.apple.com/documentation/foundation/nscalendar/compare(_:to:tounitgranularity:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# compare(_:to:toUnitGranularity:)

*Instance Method*

Indicates the ordering of two given dates based on their components down to a given unit granularity.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func compare(_ date1: Date, to date2: Date, toUnitGranularity unit: NSCalendar.Unit) -> ComparisonResult
```

## Parameters

- `date1`: The first date to compare.
- `date2`: The second date to compare.
- `unit`: The smallest unit that must, along with all larger units, be equal for the given dates to be considered the same. For possible values, see [`NSCalendar.Unit`](unit.md).

## Return Value

`NSOrderedSame` if the dates are the same down to the given granularity, otherwise `NSOrderedAscending` or `NSOrderedDescending`.

## See Also

### Comparing Dates

- [`isDate(_:equalTo:toUnitGranularity:)`](isdate(__equalto_tounitgranularity_)~2ff7fd.md) — Indicates whether two dates are equal to a given unit of granularity.
- [`isDate(_:inSameDayAs:)`](isdate(__insamedayas_)~684900.md) — Indicates whether two dates are in the same day.
- [`isDateInToday(_:)`](isdateintoday(__)~b9ef78.md) — Indicates whether the given date is in “today.”
- [`isDateInTomorrow(_:)`](isdateintomorrow(__)~18aafd.md) — Indicates whether the given date is in “tomorrow.”
- [`isDateInWeekend(_:)`](isdateinweekend(__)~6a5446.md) — Indicates whether a given date falls within a weekend period, as defined by the calendar and the calendar’s locale.
- [`isDateInYesterday(_:)`](isdateinyesterday(__)~32b1b6.md) — Indicates whether the given date is in “yesterday.”
