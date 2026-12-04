---
title: "newBackgroundContext()"
path: /documentation/coredata/nspersistentcontainer/newbackgroundcontext()
url: https://developer.apple.com/documentation/coredata/nspersistentcontainer/newbackgroundcontext()
kind: method
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# newBackgroundContext()

*Instance Method*

Returns a new managed object context that executes on a private queue.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func newBackgroundContext() -> NSManagedObjectContext
```

## Return Value

A newly created private managed object context.

## Mentioned in

- [Using Core Data in the background](../using-core-data-in-the-background.md)

## Discussion

Invoking this method causes the persistent container to create and return a new [`NSManagedObjectContext`](../nsmanagedobjectcontext.md) with the [`concurrencyType`](../nsmanagedobjectcontext/concurrencytype-swift.property.md) set to [`NSManagedObjectContextConcurrencyType.privateQueueConcurrencyType`](../nsmanagedobjectcontextconcurrencytype/privatequeueconcurrencytype.md). This new context will be associated with the [`NSPersistentStoreCoordinator`](../nspersistentstorecoordinator.md) directly and is set to consume [`NSManagedObjectContextDidSave`](../../foundation/nsnotification/name-swift.struct/nsmanagedobjectcontextdidsave.md) broadcasts automatically.

## See Also

### Acquiring Contexts

- [`viewContext`](viewcontext.md) — The main queue’s managed object context.
