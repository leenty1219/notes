---
title: "TimeZone.SystemTimeZoneDidChangeMessage"
path: /documentation/foundation/timezone/systemtimezonedidchangemessage
url: https://developer.apple.com/documentation/foundation/timezone/systemtimezonedidchangemessage
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# TimeZone.SystemTimeZoneDidChangeMessage

*Structure*

A message the system sends when the system time zone changes.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct SystemTimeZoneDidChangeMessage
```

## Overview

Observe this message with the identifier [`systemTimeZoneDidChange`](../notificationcenter/messageidentifier/systemtimezonedidchange.md), or specify its type directly to the `addObserver(of:for:using:)` method. The [`Subject`](../notificationcenter/mainactormessage/subject.md) of this message type is [`TimeZone`](../timezone.md).

This message interoperates with the notification [`NSSystemTimeZoneDidChange`](../nsnotification/name-swift.struct/nssystemtimezonedidchange.md). The system notifies observers of the message when the [`NotificationCenter`](../notificationcenter.md) posts the notification. Similarly, the system notifies observers of the notification when it posts the message.

## Topics

### Creating a message for a system time zone change

- [`init(previousTimeZone:)`](systemtimezonedidchangemessage/init(previoustimezone_)~472cac.md) — Creates a message for a change in the system time zone.

### Accessing message properties

- [`previousTimeZone`](systemtimezonedidchangemessage/previoustimezone.md) — The previous system time zone, prior to the change.

## Relationships

### Conforms To

- [`NotificationCenter.MainActorMessage`](../notificationcenter/mainactormessage.md) — A protocol for creating types that you can post to a notification center and bind to the main actor.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
