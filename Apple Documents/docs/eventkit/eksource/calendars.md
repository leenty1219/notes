---
title: "calendars"
path: /documentation/eventkit/eksource/calendars
url: https://developer.apple.com/documentation/eventkit/eksource/calendars
kind: property
module: EventKit
platforms: "watchOS 2.0+ (deprecated 2.0)"
---

# calendars

*Instance Property*

The calendars that belong to this source object.

**Availability:** watchOS 2.0+ (deprecated 2.0)

```swift
var calendars: Set<EKCalendar> { get }
```

## Discussion

> **Note**
>
>  This property is not available in macOS.

## See Also

### Accessing Calendars

- [`calendars(for:)`](calendars(for_)~9c736f.md) — Returns the calendars that belong to this source object that support a particular entity type.
