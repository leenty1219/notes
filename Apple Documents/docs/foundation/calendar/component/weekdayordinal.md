---
title: "Calendar.Component.weekdayOrdinal"
path: /documentation/foundation/calendar/component/weekdayordinal
url: https://developer.apple.com/documentation/foundation/calendar/component/weekdayordinal
kind: case
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Calendar.Component.weekdayOrdinal

*Case*

Identifier for the weekday ordinal unit.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case weekdayOrdinal
```

## Discussion

The weekday ordinal unit describes ordinal position within the month unit of the corresponding weekday unit. For example, in the Gregorian calendar a weekday ordinal unit of `2` for a weekday unit `3` indicates “the second Tuesday in the month”.

## See Also

### Specifying Weeks and Days

- [`Calendar.Component.weekOfYear`](weekofyear.md) — Identifier for the week of the year unit.
- [`Calendar.Component.weekOfMonth`](weekofmonth.md) — Identifier for the week of the month calendar unit.
- [`Calendar.Component.weekday`](weekday.md) — Identifier for the weekday unit.
- [`Calendar.Component.day`](day.md) — Identifier for the day unit.
