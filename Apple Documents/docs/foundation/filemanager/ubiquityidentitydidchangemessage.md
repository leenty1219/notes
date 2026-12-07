---
title: "FileManager.UbiquityIdentityDidChangeMessage"
path: /documentation/foundation/filemanager/ubiquityidentitydidchangemessage
url: https://developer.apple.com/documentation/foundation/filemanager/ubiquityidentitydidchangemessage
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# FileManager.UbiquityIdentityDidChangeMessage

*Structure*

A message a file manager sends after the iCloud (“ubiquity”) identity changes.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct UbiquityIdentityDidChangeMessage
```

## Overview

The system generates this notification when the user logs in to or out of an iCloud account or enables or disables the syncing of documents and data. This notification is your cue to update caches and any interface elements displaying iCloud–related content. For example, hide all references to iCloud files when the user logs out of iCloud.

When your app receives this notification, get the new token from the [`ubiquityIdentityToken`](ubiquityidentitytoken.md) instance property. The value of that token is `nil` if the a person disabled iCloud or logged out.

Observe this message with the identifier [`ubiquityIdentityDidChange`](../notificationcenter/messageidentifier/ubiquityidentitydidchange.md), or specify its type directly to the `addObserver(of:for:using:)` method. The [`Subject`](../notificationcenter/mainactormessage/subject.md) of this message type is [`FileManager`](../filemanager.md).

This message interoperates with the notification [`NSUbiquityIdentityDidChange`](../nsnotification/name-swift.struct/nsubiquityidentitydidchange.md). The system notifies observers of the message when the [`NotificationCenter`](../notificationcenter.md) posts the notification. Similarly, the system notifies observers of the notification when it posts the message.

## Topics

### Creating a message

- [`init()`](ubiquityidentitydidchangemessage/init().md) — Creates a message for a ubiquity identity change.

## Relationships

### Conforms To

- [`NotificationCenter.MainActorMessage`](../notificationcenter/mainactormessage.md) — A protocol for creating types that you can post to a notification center and bind to the main actor.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
