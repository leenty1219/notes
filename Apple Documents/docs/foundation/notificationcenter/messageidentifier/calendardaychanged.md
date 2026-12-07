---
title: "calendarDayChanged"
path: /documentation/foundation/notificationcenter/messageidentifier/calendardaychanged
url: https://developer.apple.com/documentation/foundation/notificationcenter/messageidentifier/calendardaychanged
kind: property
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# calendarDayChanged

*Type Property*

An identifier for a message about a change in calendar day.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static var calendarDayChanged: NotificationCenter.BaseMessageIdentifier<Calendar.CalendarDayChangedMessage> { get }
```

## Discussion

Use this identifier with [`NotificationCenter`](../../notificationcenter.md)’s `addObserver(of:for:using:)` or `messages(of:for:bufferSize:)` methods to observe messages of type [`Calendar.CalendarDayChangedMessage`](../../calendar/calendardaychangedmessage.md).

## See Also

### Identifying calendar, date, and time zone messages

- [`systemClockDidChange`](systemclockdidchange.md) — An identifier for a message about a change in the system clock.
- [`systemTimeZoneDidChange`](systemtimezonedidchange.md) — An identifier for a message about a change in the system time zone.
