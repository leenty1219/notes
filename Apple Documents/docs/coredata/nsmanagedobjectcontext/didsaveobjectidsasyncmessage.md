---
title: "NSManagedObjectContext.DidSaveObjectIDsAsyncMessage"
path: /documentation/coredata/nsmanagedobjectcontext/didsaveobjectidsasyncmessage
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/didsaveobjectidsasyncmessage
kind: struct
module: Core Data
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# NSManagedObjectContext.DidSaveObjectIDsAsyncMessage

*Structure*

Posted after a private queue context saves, containing object IDs rather than full objects.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct DidSaveObjectIDsAsyncMessage
```

## Overview

Only use this message type for contexts with `NSPrivateQueueConcurrencyType`. For main queue contexts, use [`NSManagedObjectContext.DidSaveObjectIDsMessage`](didsaveobjectidsmessage.md).

## Topics

### Instance Properties

- [`context`](didsaveobjectidsasyncmessage/context.md)
- [`deletedIDs`](didsaveobjectidsasyncmessage/deletedids.md) — Object IDs of objects that were deleted during this save.
- [`historyToken`](didsaveobjectidsasyncmessage/historytoken.md) — The persistent history token representing the state after the save.
- [`insertedIDs`](didsaveobjectidsasyncmessage/insertedids.md) — Object IDs of objects that were inserted during this save.
- [`invalidatedIDs`](didsaveobjectidsasyncmessage/invalidatedids.md) — Object IDs of objects that were invalidated during this save.
- [`queryGeneration`](didsaveobjectidsasyncmessage/querygeneration.md) — Query generation token after the save.
- [`refreshedIDs`](didsaveobjectidsasyncmessage/refreshedids.md) — Object IDs of objects that were refreshed during this save.
- [`updatedIDs`](didsaveobjectidsasyncmessage/updatedids.md) — Object IDs of objects that were updated during this save.

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../../foundation/notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
