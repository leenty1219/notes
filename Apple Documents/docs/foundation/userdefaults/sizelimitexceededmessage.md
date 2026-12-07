---
title: "UserDefaults.SizeLimitExceededMessage"
path: /documentation/foundation/userdefaults/sizelimitexceededmessage
url: https://developer.apple.com/documentation/foundation/userdefaults/sizelimitexceededmessage
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# UserDefaults.SizeLimitExceededMessage

*Structure*

A message the system sends when the size of the data in the defaults database exceeds the maximum.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct SizeLimitExceededMessage
```

## Overview

In tvOS, the system posts this message as a warning when the size of your app’s defaults database reaches 512 kilobytes. If your app continues to write to the defaults database, the system terminates your app when the database reaches or exceeds 1 megabyte in size.

The system doesn’t post size exceeded messages for platforms other than tvOS. The system posts this message on your app’s main thread.

Observe this message with the identifier [`sizeLimitExceeded`](../notificationcenter/messageidentifier/sizelimitexceeded.md), or specify its type directly to the `addObserver(of:for:using:)` method. The [`Subject`](../notificationcenter/mainactormessage/subject.md) of this message type is [`UserDefaults`](../userdefaults.md).

This message interoperates with the notification [`sizeLimitExceededNotification`](sizelimitexceedednotification.md). The system notifies observers of the message when the [`NotificationCenter`](../notificationcenter.md) posts the notification. Similarly, the system notifies observers of the notification when it posts the message.

## Topics

### Creating a message

- [`init()`](sizelimitexceededmessage/init().md) — Creates a message when the user defaults database of a tvOS app exceeds its maximum size.

## Relationships

### Conforms To

- [`NotificationCenter.MainActorMessage`](../notificationcenter/mainactormessage.md) — A protocol for creating types that you can post to a notification center and bind to the main actor.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Monitoring settings changes and issues

- [`UserDefaults.DidChangeMessage`](didchangemessage.md) — A message the system sends when a user-defaults setting changes.
- [`didChangeNotification`](didchangenotification.md) — Posted when the current process changes the value of a setting.
- [`sizeLimitExceededNotification`](sizelimitexceedednotification.md) — Posted when the amount of data in the defaults database exceeds the allowed maximum.
