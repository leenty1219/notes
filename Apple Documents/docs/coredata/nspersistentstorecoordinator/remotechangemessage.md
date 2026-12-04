---
title: "NSPersistentStoreCoordinator.RemoteChangeMessage"
path: /documentation/coredata/nspersistentstorecoordinator/remotechangemessage
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/remotechangemessage
kind: struct
module: Core Data
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# NSPersistentStoreCoordinator.RemoteChangeMessage

*Structure*

Posted when a store receives a remote change notification from another process.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct RemoteChangeMessage
```

## Topics

### Instance Properties

- [`historyToken`](remotechangemessage/historytoken.md) — The persistent history token representing the state after the remote change.
- [`persistentStoreCoordinator`](remotechangemessage/persistentstorecoordinator.md)
- [`storeURL`](remotechangemessage/storeurl.md) — The URL of the store that changed.
- [`storeUUID`](remotechangemessage/storeuuid.md) — The UUID of the store that changed.

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../../foundation/notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
