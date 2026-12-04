---
title: "CFCalendarSetFirstWeekday(_:_:)"
path: /documentation/corefoundation/cfcalendarsetfirstweekday(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcalendarsetfirstweekday(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCalendarSetFirstWeekday(_:_:)

*Function*

Sets the first weekday for a calendar.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCalendarSetFirstWeekday(_ calendar: CFCalendar!, _ wkdy: CFIndex)
```

## Parameters

- `calendar`: The calendar to modify.
- `wkdy`: The index to set for the first weekday of `calendar`.

## See Also

### Getting and Setting Day Information

- [`CFCalendarGetFirstWeekday(_:)`](cfcalendargetfirstweekday(__)~fafd3a.md) — Returns the index of first weekday for a specified calendar.
- [`CFCalendarGetMinimumDaysInFirstWeek(_:)`](cfcalendargetminimumdaysinfirstweek(__)~e62113.md) — Returns the minimum number of days in the first week of a specified calendar.
- [`CFCalendarSetMinimumDaysInFirstWeek(_:_:)`](cfcalendarsetminimumdaysinfirstweek(____)~856a81.md) — Sets the minimum number of days in the first week of a specified calendar.
