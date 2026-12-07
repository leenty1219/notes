---
title: "NSPersistentStoreCoordinator.StoresDidChangeMessage"
path: /documentation/coredata/nspersistentstorecoordinator/storesdidchangemessage
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/storesdidchangemessage
kind: struct
module: Core Data
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# NSPersistentStoreCoordinator.StoresDidChangeMessage

*Structure*

Posted when stores are added to or removed from the persistent store coordinator on the main queue.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct StoresDidChangeMessage
```

## Topics

### Instance Properties

- [`addedStores`](storesdidchangemessage/addedstores.md) — Stores that were added during this change.
- [`persistentStoreCoordinator`](storesdidchangemessage/persistentstorecoordinator.md)
- [`removedStores`](storesdidchangemessage/removedstores.md) — Stores that were removed during this change.
- [`uuidChangedStores`](storesdidchangemessage/uuidchangedstores.md)

## Relationships

### Conforms To

- [`NotificationCenter.MainActorMessage`](../../foundation/notificationcenter/mainactormessage.md) — A protocol for creating types that you can post to a notification center and bind to the main actor.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
