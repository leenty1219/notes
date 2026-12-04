---
title: "CFCalendarGetMinimumDaysInFirstWeek(_:)"
path: /documentation/corefoundation/cfcalendargetminimumdaysinfirstweek(_:)
url: https://developer.apple.com/documentation/corefoundation/cfcalendargetminimumdaysinfirstweek(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCalendarGetMinimumDaysInFirstWeek(_:)

*Function*

Returns the minimum number of days in the first week of a specified calendar.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCalendarGetMinimumDaysInFirstWeek(_ calendar: CFCalendar!) -> CFIndex
```

## Parameters

- `calendar`: The calendar to examine.

## Return Value

The minimum number of days in the first week of `calendar`.

## See Also

### Getting and Setting Day Information

- [`CFCalendarGetFirstWeekday(_:)`](cfcalendargetfirstweekday(__)~fafd3a.md) — Returns the index of first weekday for a specified calendar.
- [`CFCalendarSetFirstWeekday(_:_:)`](cfcalendarsetfirstweekday(____)~d9c054.md) — Sets the first weekday for a calendar.
- [`CFCalendarSetMinimumDaysInFirstWeek(_:_:)`](cfcalendarsetminimumdaysinfirstweek(____)~856a81.md) — Sets the minimum number of days in the first week of a specified calendar.
