---
title: "NSManagedObjectContext.DidSaveObjectIDsMessage"
path: /documentation/coredata/nsmanagedobjectcontext/didsaveobjectidsmessage
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/didsaveobjectidsmessage
kind: struct
module: Core Data
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# NSManagedObjectContext.DidSaveObjectIDsMessage

*Structure*

Posted after a main queue context saves, containing object IDs rather than full objects.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct DidSaveObjectIDsMessage
```

## Overview

Only use this message type for contexts with `NSMainQueueConcurrencyType`.

## Topics

### Instance Properties

- [`context`](didsaveobjectidsmessage/context.md)
- [`deletedIDs`](didsaveobjectidsmessage/deletedids.md) — Object IDs of objects that were deleted during this save.
- [`historyToken`](didsaveobjectidsmessage/historytoken.md) — The persistent history token representing the state after the save.
- [`insertedIDs`](didsaveobjectidsmessage/insertedids.md) — Object IDs of objects that were inserted during this save.
- [`invalidatedIDs`](didsaveobjectidsmessage/invalidatedids.md) — Object IDs of objects that were invalidated during this save.
- [`queryGeneration`](didsaveobjectidsmessage/querygeneration.md) — Query generation token after the save.
- [`refreshedIDs`](didsaveobjectidsmessage/refreshedids.md) — Object IDs of objects that were refreshed during this save.
- [`updatedIDs`](didsaveobjectidsmessage/updatedids.md) — Object IDs of objects that were updated during this save.

## Relationships

### Conforms To

- [`NotificationCenter.MainActorMessage`](../../foundation/notificationcenter/mainactormessage.md) — A protocol for creating types that you can post to a notification center and bind to the main actor.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
