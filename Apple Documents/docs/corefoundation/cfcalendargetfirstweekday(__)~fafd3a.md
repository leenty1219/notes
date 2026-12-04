---
title: "CFCalendarGetFirstWeekday(_:)"
path: /documentation/corefoundation/cfcalendargetfirstweekday(_:)
url: https://developer.apple.com/documentation/corefoundation/cfcalendargetfirstweekday(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCalendarGetFirstWeekday(_:)

*Function*

Returns the index of first weekday for a specified calendar.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCalendarGetFirstWeekday(_ calendar: CFCalendar!) -> CFIndex
```

## Parameters

- `calendar`: The calendar to examine.

## Return Value

The index of the first weekday of the specified calendar.

## See Also

### Getting and Setting Day Information

- [`CFCalendarSetFirstWeekday(_:_:)`](cfcalendarsetfirstweekday(____)~d9c054.md) — Sets the first weekday for a calendar.
- [`CFCalendarGetMinimumDaysInFirstWeek(_:)`](cfcalendargetminimumdaysinfirstweek(__)~e62113.md) — Returns the minimum number of days in the first week of a specified calendar.
- [`CFCalendarSetMinimumDaysInFirstWeek(_:_:)`](cfcalendarsetminimumdaysinfirstweek(____)~856a81.md) — Sets the minimum number of days in the first week of a specified calendar.
