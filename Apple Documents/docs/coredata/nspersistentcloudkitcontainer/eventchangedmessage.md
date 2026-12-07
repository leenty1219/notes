---
title: "NSPersistentCloudKitContainer.EventChangedMessage"
path: /documentation/coredata/nspersistentcloudkitcontainer/eventchangedmessage
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainer/eventchangedmessage
kind: struct
module: Core Data
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# NSPersistentCloudKitContainer.EventChangedMessage

*Structure*

Posted when a CloudKit event occurs on the CloudKit private serial queue.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct EventChangedMessage
```

## Topics

### Instance Properties

- [`event`](eventchangedmessage/event.md) — The CloudKit event that triggered this notification.

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../../foundation/notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
