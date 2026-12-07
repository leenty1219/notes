---
title: "timeZone"
path: /documentation/foundation/locale/components/timezone
url: https://developer.apple.com/documentation/foundation/locale/components/timezone
kind: property
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# timeZone

*Instance Property*

The time zone used by the locale.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var timeZone: TimeZone?
```

## Discussion

Set this value to specify a time zone associated with the locale.

This property corresponds to the `tz` key of the Unicode BCP 47 extension.

## See Also

### Specifying date and time components

- [`calendar`](calendar.md) — The calendar used by the locale.
- [`Calendar.Identifier`](../../calendar/identifier-swift.enum.md) — An enumeration for the available calendars.
- [`firstDayOfWeek`](firstdayofweek.md) — The first day of the week as represented by this locale.
- [`Locale.Weekday`](../weekday.md) — A type that represents weekdays, used for indicating a locale’s first day of the week.
- [`hourCycle`](hourcycle.md) — The hour cycle used by the locale, like one-to-twelve or zero-to-twenty-three.
- [`Locale.HourCycle`](../hourcycle-swift.enum.md) — A type that represents the hour cycle used in a locale, like one-to-twelve or zero-to-twenty-three.
