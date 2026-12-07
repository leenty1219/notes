---
title: "NSManagedObjectContext.ObjectsDidChangeMessage"
path: /documentation/coredata/nsmanagedobjectcontext/objectsdidchangemessage
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/objectsdidchangemessage
kind: struct
module: Core Data
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# NSManagedObjectContext.ObjectsDidChangeMessage

*Structure*

Posted when objects in a main queue context change (inserted, updated, deleted, refreshed, or invalidated).

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct ObjectsDidChangeMessage
```

## Overview

Only use this message type for contexts with `NSMainQueueConcurrencyType`.

## Topics

### Instance Properties

- [`context`](objectsdidchangemessage/context.md)
- [`deleted`](objectsdidchangemessage/deleted.md) — Objects that were deleted.
- [`inserted`](objectsdidchangemessage/inserted.md) — Objects that were inserted.
- [`invalidated`](objectsdidchangemessage/invalidated.md) — Objects that were invalidated.
- [`invalidatedAll`](objectsdidchangemessage/invalidatedall.md) — True if all objects in the context were invalidated.
- [`refreshed`](objectsdidchangemessage/refreshed.md) — Objects that were refreshed.
- [`updated`](objectsdidchangemessage/updated.md) — Objects that were updated.

## Relationships

### Conforms To

- [`NotificationCenter.MainActorMessage`](../../foundation/notificationcenter/mainactormessage.md) — A protocol for creating types that you can post to a notification center and bind to the main actor.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
