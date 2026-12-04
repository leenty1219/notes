---
title: "ProcessInfo.ThermalStateDidChangeMessage"
path: /documentation/foundation/processinfo/thermalstatedidchangemessage
url: https://developer.apple.com/documentation/foundation/processinfo/thermalstatedidchangemessage
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# ProcessInfo.ThermalStateDidChangeMessage

*Structure*

A message the system sends when the device’s thermal state changes.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct ThermalStateDidChangeMessage
```

## Overview

To observe this message, access the [`thermalState`](thermalstate-swift.property.md) property prior to adding your observer.

Observe this message with the identifier [`thermalStateDidChange`](../notificationcenter/messageidentifier/thermalstatedidchange.md), or specify its type directly to the `addObserver(of:for:using:)` method. The [`Subject`](../notificationcenter/mainactormessage/subject.md) of this message type is [`ProcessInfo`](../processinfo.md).

This message interoperates with the notification [`thermalStateDidChangeNotification`](thermalstatedidchangenotification.md). The system notifies observers of the message when the [`NotificationCenter`](../notificationcenter.md) posts the notification. Similarly, the system notifies observers of the notification when it posts the message.

## Topics

### Creating a message

- [`init()`](thermalstatedidchangemessage/init().md) — Creates a message about a thermal state change.

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Working with notification messsages

- [`ProcessInfo.PowerStateDidChangeMessage`](powerstatedidchangemessage.md) — A message the system sends when the device’s power state changes.
