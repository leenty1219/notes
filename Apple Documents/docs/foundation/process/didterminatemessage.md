---
title: "Process.DidTerminateMessage"
path: /documentation/foundation/process/didterminatemessage
url: https://developer.apple.com/documentation/foundation/process/didterminatemessage
kind: struct
module: Foundation
platforms: "macOS 26.0+"
---

# Process.DidTerminateMessage

*Structure*

A message the system sends when a task stops operation.

**Availability:** macOS 26.0+

```swift
struct DidTerminateMessage
```

## Overview

Observe this message with the identifier [`didTerminate`](../notificationcenter/messageidentifier/didterminate.md), or specify its type directly to the `addObserver(of:for:using:)` method. The [`Subject`](../notificationcenter/mainactormessage/subject.md) of this message type is [`Process`](../process.md).

This message interoperates with the notification [`didTerminateNotification`](didterminatenotification.md). The system notifies observers of the message when the [`NotificationCenter`](../notificationcenter.md) posts the notification. Similarly, the system notifies observers of the notification when it posts the message.

## Topics

### Creating a message

- [`init()`](didterminatemessage/init().md) — Creates a message about a stopped task.

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
