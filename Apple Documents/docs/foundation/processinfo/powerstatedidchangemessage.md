---
title: "ProcessInfo.PowerStateDidChangeMessage"
path: /documentation/foundation/processinfo/powerstatedidchangemessage
url: https://developer.apple.com/documentation/foundation/processinfo/powerstatedidchangemessage
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# ProcessInfo.PowerStateDidChangeMessage

*Structure*

A message the system sends when the device’s power state changes.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct PowerStateDidChangeMessage
```

## Overview

After your observer receives this notification, query the [`isLowPowerModeEnabled`](islowpowermodeenabled.md) property to determine the current power state of the device. If Low Power Mode is active, take appropriate steps to reduce activity in your app. Otherwise, your app can resume normal operations.

Observe this message with the identifier [`powerStateDidChange`](../notificationcenter/messageidentifier/powerstatedidchange.md), or specify its type directly to the `addObserver(of:for:using:)` method. The [`Subject`](../notificationcenter/mainactormessage/subject.md) of this message type is [`ProcessInfo`](../processinfo.md).

This message interoperates with the notification [`NSProcessInfoPowerStateDidChange`](../nsnotification/name-swift.struct/nsprocessinfopowerstatedidchange.md). The system notifies observers of the message when the [`NotificationCenter`](../notificationcenter.md) posts the notification. Similarly, the system notifies observers of the notification when it posts the message.

## Topics

### Creating a message

- [`init()`](powerstatedidchangemessage/init().md) — Creates a message about a power state change.

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Working with notification messsages

- [`ProcessInfo.ThermalStateDidChangeMessage`](thermalstatedidchangemessage.md) — A message the system sends when the device’s thermal state changes.
