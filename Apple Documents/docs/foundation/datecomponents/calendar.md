---
title: "calendar"
path: /documentation/foundation/datecomponents/calendar
url: https://developer.apple.com/documentation/foundation/datecomponents/calendar
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# calendar

*Instance Property*

The calendar used to interpret the other values in this structure.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var calendar: Calendar? { get set }
```

## Discussion

> **Note**
>
>  API which uses `DateComponents` may have different behavior if this value is `nil`. For example, assuming the current calendar or ignoring certain values.

## See Also

### Initializing Date Components

- [`init(calendar:timeZone:era:year:month:day:hour:minute:second:nanosecond:weekday:weekdayOrdinal:quarter:weekOfMonth:weekOfYear:yearForWeekOfYear:)`](init(calendar_timezone_era_year_month_day_hour_minute_second_nanosecond_weekday_weekdayordinal_quarter_weekofmonth_weeko~88cf40.md) — Initializes a date components value, optionally specifying values for its fields.
- [`timeZone`](timezone.md) — A time zone.
