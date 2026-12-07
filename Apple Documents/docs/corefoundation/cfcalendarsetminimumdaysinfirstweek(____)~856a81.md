---
title: "CFCalendarSetMinimumDaysInFirstWeek(_:_:)"
path: /documentation/corefoundation/cfcalendarsetminimumdaysinfirstweek(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcalendarsetminimumdaysinfirstweek(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCalendarSetMinimumDaysInFirstWeek(_:_:)

*Function*

Sets the minimum number of days in the first week of a specified calendar.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCalendarSetMinimumDaysInFirstWeek(_ calendar: CFCalendar!, _ mwd: CFIndex)
```

## Parameters

- `calendar`: The calendar to modify.
- `mwd`: The number to set as the minimum number of days in the first week of `calendar`.

## See Also

### Getting and Setting Day Information

- [`CFCalendarGetFirstWeekday(_:)`](cfcalendargetfirstweekday(__)~fafd3a.md) — Returns the index of first weekday for a specified calendar.
- [`CFCalendarSetFirstWeekday(_:_:)`](cfcalendarsetfirstweekday(____)~d9c054.md) — Sets the first weekday for a calendar.
- [`CFCalendarGetMinimumDaysInFirstWeek(_:)`](cfcalendargetminimumdaysinfirstweek(__)~e62113.md) — Returns the minimum number of days in the first week of a specified calendar.
