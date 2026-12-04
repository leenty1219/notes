---
title: "NSManagedObjectContext.DidSaveMessage"
path: /documentation/coredata/nsmanagedobjectcontext/didsavemessage
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/didsavemessage
kind: struct
module: Core Data
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# NSManagedObjectContext.DidSaveMessage

*Structure*

Posted after a main queue context saves.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct DidSaveMessage
```

## Overview

Only use this message type for contexts with `NSMainQueueConcurrencyType`.

## Topics

### Instance Properties

- [`context`](didsavemessage/context.md)
- [`deleted`](didsavemessage/deleted.md) — Managed objects that were deleted during this save.
- [`historyToken`](didsavemessage/historytoken.md)
- [`inserted`](didsavemessage/inserted.md) — Managed objects that were inserted during this save.
- [`queryGeneration`](didsavemessage/querygeneration.md) — Query generation token after the save.
- [`updated`](didsavemessage/updated.md) — Managed objects that were updated during this save.

## Relationships

### Conforms To

- [`NotificationCenter.MainActorMessage`](../../foundation/notificationcenter/mainactormessage.md) — A protocol for creating types that you can post to a notification center and bind to the main actor.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
