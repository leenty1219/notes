---
title: "current"
path: /documentation/foundation/nscalendar/current
url: https://developer.apple.com/documentation/foundation/nscalendar/current
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# current

*Type Property*

The user’s current calendar.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var current: Calendar { get }
```

## Return Value

The logical calendar for the current user.

## Discussion

The returned calendar is formed from the settings for the current user’s chosen system locale overlaid with any custom settings the user has specified in System Preferences. Settings you get from this calendar do not change as System Preferences are changed, so that your operations are consistent  (contrast with [`autoupdatingCurrent`](autoupdatingcurrent.md)).

## See Also

### Related Documentation

- [Date and Time Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DatesAndTimes/DatesAndTimes.html#//apple_ref/doc/uid/10000039i)
- [Data Formatting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DataFormatting/DataFormatting.html#//apple_ref/doc/uid/10000029i)
- [`init(calendarIdentifier:)`](init(calendaridentifier_)~ad0360.md) — Initializes a calendar according to a given identifier.
- [`calendarIdentifier`](calendaridentifier.md) — An identifier for the calendar.

### Getting the User’s Calendar

- [`autoupdatingCurrent`](autoupdatingcurrent.md) — A calendar that tracks changes to user’s preferred calendar.
