---
title: "NSPersistentStoreCoordinator.StoresDidChangeAsyncMessage"
path: /documentation/coredata/nspersistentstorecoordinator/storesdidchangeasyncmessage
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/storesdidchangeasyncmessage
kind: struct
module: Core Data
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# NSPersistentStoreCoordinator.StoresDidChangeAsyncMessage

*Structure*

Posted when stores are added to or removed from the persistent store coordinator on a background queue.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct StoresDidChangeAsyncMessage
```

## Topics

### Instance Properties

- [`addedStores`](storesdidchangeasyncmessage/addedstores.md) — Stores that were added during this change.
- [`persistentStoreCoordinator`](storesdidchangeasyncmessage/persistentstorecoordinator.md)
- [`removedStores`](storesdidchangeasyncmessage/removedstores.md) — Stores that were removed during this change.
- [`uuidChangedStores`](storesdidchangeasyncmessage/uuidchangedstores.md)

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../../foundation/notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
