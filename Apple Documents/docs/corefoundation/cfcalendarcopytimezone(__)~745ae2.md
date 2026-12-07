---
title: "CFCalendarCopyTimeZone(_:)"
path: /documentation/corefoundation/cfcalendarcopytimezone(_:)
url: https://developer.apple.com/documentation/corefoundation/cfcalendarcopytimezone(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCalendarCopyTimeZone(_:)

*Function*

Returns a time zone object for a specified calendar.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCalendarCopyTimeZone(_ calendar: CFCalendar!) -> CFTimeZone!
```

## Parameters

- `calendar`: The calendar to examine.

## Return Value

A copy of the time zone object for the specified calendar. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Getting and Setting the Time Zone

- [`CFCalendarSetTimeZone(_:_:)`](cfcalendarsettimezone(____)~3b1f94.md) — Sets the time zone for a calendar.
