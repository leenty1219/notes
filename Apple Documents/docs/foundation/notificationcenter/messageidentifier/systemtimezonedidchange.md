---
title: "systemTimeZoneDidChange"
path: /documentation/foundation/notificationcenter/messageidentifier/systemtimezonedidchange
url: https://developer.apple.com/documentation/foundation/notificationcenter/messageidentifier/systemtimezonedidchange
kind: property
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# systemTimeZoneDidChange

*Type Property*

An identifier for a message about a change in the system time zone.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static var systemTimeZoneDidChange: NotificationCenter.BaseMessageIdentifier<TimeZone.SystemTimeZoneDidChangeMessage> { get }
```

## Discussion

Use this identifier with [`NotificationCenter`](../../notificationcenter.md)’s `addObserver(of:for:using:)` or `messages(of:for:bufferSize:)` methods to observe messages of type [`TimeZone.SystemTimeZoneDidChangeMessage`](../../timezone/systemtimezonedidchangemessage.md).

## See Also

### Identifying calendar, date, and time zone messages

- [`calendarDayChanged`](calendardaychanged.md) — An identifier for a message about a change in calendar day.
- [`systemClockDidChange`](systemclockdidchange.md) — An identifier for a message about a change in the system clock.
