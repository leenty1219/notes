---
title: "assign(_:to:)"
path: /documentation/coredata/nsmanagedobjectcontext/assign(_:to:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/assign(_:to:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# assign(_:to:)

*Instance Method*

Specifies the store in which a newly inserted object will be saved.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func assign(_ object: Any, to store: NSPersistentStore)
```

## Parameters

- `object`: A managed object.
- `store`: A persistent store.

## Discussion

You can obtain a store from the persistent store coordinator, using for example [`persistentStore(for:)`](../nspersistentstorecoordinator/persistentstore(for_)~367327.md).

### Special Considerations

It is only necessary to use this method if the receiver’s persistent store coordinator manages multiple writable stores that have `object`‘s entity in their configuration. Maintaining configurations in the managed object model can eliminate the need for invoking this method directly in many situations. If the receiver’s persistent store coordinator manages only a single writable store, or if only one store has `object`’s entity in its model, `object` will automatically be assigned to that store.

## See Also

### Related Documentation

- [`persistentStoreCoordinator`](persistentstorecoordinator.md) — The persistent store coordinator of the context.

### Handling managed objects

- [`shouldDeleteInaccessibleFaults`](shoulddeleteinaccessiblefaults.md) — A Boolean value that determines whether the context turns inaccessible faults into deleted objects.
- [`insertedObjects`](insertedobjects.md) — The set of objects that have been inserted into the context but not yet saved in a persistent store.
- [`updatedObjects`](updatedobjects.md) — The set of objects registered with the context that have uncommitted changes.
- [`deletedObjects`](deletedobjects.md) — The set of objects that will be removed from their persistent store during the next save operation.
- [`shouldHandleInaccessibleFault(_:for:triggeredByProperty:)`](shouldhandleinaccessiblefault(__for_triggeredbyproperty_)~f2a113.md) — Creates a log of the inaccessible fault.
- [`insert(_:)`](insert(__)~85d6ba.md) — Registers an object to be inserted in the context’s persistent store the next time changes are saved.
- [`delete(_:)`](delete(__)~aa49e4.md) — Specifies an object that should be removed from its persistent store when changes are committed.
- [`obtainPermanentIDs(for:)`](obtainpermanentids(for_)~8dca15.md) — Converts to permanent IDs the object IDs of the objects in a given array.
- [`detectConflicts(for:)`](detectconflicts(for_)~72de1a.md) — Marks an object for conflict detection.
- [`refresh(_:mergeChanges:)`](refresh(__mergechanges_)~e662e7.md) — Updates the persistent properties of a managed object to use the latest values from the persistent store.
- [`processPendingChanges()`](processpendingchanges().md) — Forces the context to process changes to the object graph.
- [`observeValue(forKeyPath:of:change:context:)`](observevalue(forkeypath_of_change_context_)~7195e1.md) — Allows a context that has registered as an observer of a value to be notified of a change to that value.
