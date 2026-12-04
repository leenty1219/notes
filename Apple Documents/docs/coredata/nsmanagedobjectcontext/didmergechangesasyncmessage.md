---
title: "NSManagedObjectContext.DidMergeChangesAsyncMessage"
path: /documentation/coredata/nsmanagedobjectcontext/didmergechangesasyncmessage
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/didmergechangesasyncmessage
kind: struct
module: Core Data
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# NSManagedObjectContext.DidMergeChangesAsyncMessage

*Structure*

Posted after a private queue context merges changes from another context, containing object IDs.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct DidMergeChangesAsyncMessage
```

## Overview

Only use this message type for contexts with `NSPrivateQueueConcurrencyType`. For main queue contexts, use [`NSManagedObjectContext.DidMergeChangesMessage`](didmergechangesmessage.md).

## Topics

### Instance Properties

- [`context`](didmergechangesasyncmessage/context.md)
- [`deletedIDs`](didmergechangesasyncmessage/deletedids.md) — Object IDs of objects that were deleted during the merge.
- [`historyToken`](didmergechangesasyncmessage/historytoken.md) — The persistent history token representing the state after the merge.
- [`insertedIDs`](didmergechangesasyncmessage/insertedids.md) — Object IDs of objects that were inserted during the merge.
- [`invalidatedIDs`](didmergechangesasyncmessage/invalidatedids.md) — Object IDs of objects that were invalidated during the merge.
- [`queryGeneration`](didmergechangesasyncmessage/querygeneration.md) — Query generation token after the merge.
- [`refreshedIDs`](didmergechangesasyncmessage/refreshedids.md) — Object IDs of objects that were refreshed during the merge.
- [`updatedIDs`](didmergechangesasyncmessage/updatedids.md) — Object IDs of objects that were updated during the merge.

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../../foundation/notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
