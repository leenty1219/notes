---
title: "timeZone"
path: /documentation/foundation/calendar/timezone
url: https://developer.apple.com/documentation/foundation/calendar/timezone
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# timeZone

*Instance Property*

The time zone of the calendar.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var timeZone: TimeZone { get set }
```

## See Also

### Getting Calendar Information

- [`identifier`](identifier-swift.property.md) — The identifier of the calendar.
- [`locale`](locale.md) — The locale of the calendar.
- [`firstWeekday`](firstweekday.md) — The first day of the week for the calendar.
- [`minimumDaysInFirstWeek`](minimumdaysinfirstweek.md) — The number of minimum days in the first week.
- [`maximumRange(of:)`](maximumrange(of_)~74fc5a.md) — The maximum range limits of the values that a given component can take on.
- [`minimumRange(of:)`](minimumrange(of_)~cdf6cc.md) — Returns the minimum range limits of the values that a given component can take on.
- [`ordinality(of:in:for:)`](ordinality(of_in_for_)~887df6.md) — Returns, for a given absolute time, the ordinal number of a smaller calendar component (such as a day) within a specified larger calendar component (such as a week).
- [`range(of:in:for:)`](range(of_in_for_)~4b3c67.md) — Returns the range of absolute time values that a smaller calendar component (such as a day) can take on in a larger calendar component (such as a month) that includes a specified absolute time.
