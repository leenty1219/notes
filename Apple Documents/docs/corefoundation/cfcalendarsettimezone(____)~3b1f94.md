---
title: "CFCalendarSetTimeZone(_:_:)"
path: /documentation/corefoundation/cfcalendarsettimezone(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcalendarsettimezone(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCalendarSetTimeZone(_:_:)

*Function*

Sets the time zone for a calendar.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCalendarSetTimeZone(_ calendar: CFCalendar!, _ tz: CFTimeZone!)
```

## Parameters

- `calendar`: The calendar to modify.
- `tz`: The time zone to set for `calendar`.

## See Also

### Getting and Setting the Time Zone

- [`CFCalendarCopyTimeZone(_:)`](cfcalendarcopytimezone(__)~745ae2.md) — Returns a time zone object for a specified calendar.
