---
title: "CFCalendarCopyLocale(_:)"
path: /documentation/corefoundation/cfcalendarcopylocale(_:)
url: https://developer.apple.com/documentation/corefoundation/cfcalendarcopylocale(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCalendarCopyLocale(_:)

*Function*

Returns a locale object for a specified calendar.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCalendarCopyLocale(_ calendar: CFCalendar!) -> CFLocale!
```

## Parameters

- `calendar`: The calendar to examine.

## Return Value

A copy of the locale object for the specified calendar. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Getting and Setting the Locale

- [`CFCalendarSetLocale(_:_:)`](cfcalendarsetlocale(____)~10eec3.md) — Sets the locale for a calendar.
