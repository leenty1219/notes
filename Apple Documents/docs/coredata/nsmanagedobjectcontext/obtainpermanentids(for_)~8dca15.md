---
title: "obtainPermanentIDs(for:)"
path: /documentation/coredata/nsmanagedobjectcontext/obtainpermanentids(for:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/obtainpermanentids(for:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# obtainPermanentIDs(for:)

*Instance Method*

Converts to permanent IDs the object IDs of the objects in a given array.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func obtainPermanentIDs(for objects: [NSManagedObject]) throws
```

## Parameters

- `objects`: An array of managed objects.

## Discussion

This method converts the object ID of each managed object in `objects` to a permanent ID. Although the object will have a permanent ID, it will still respond positively to [`isInserted`](../nsmanagedobject/isinserted.md) until it is saved. Any object that already has a permanent ID is ignored.

Any object not already assigned to a store is assigned based on the same rules Core Data uses for assignment during a save operation (first writable store supporting the entity, and appropriate for the instance and its related items).

### Special Considerations

This method results in a transaction with the underlying store which changes the file’s modification date.

In macOS, this results an additional consideration if you invoke this method on the managed object context associated with an instance of [`NSPersistentDocument`](../../appkit/nspersistentdocument.md). Instances of `NSDocument` need to know that they are in sync with the underlying content. To avoid problems, after invoking this method you must therefore update the document’s modification date (using [`fileModificationDate`](../../appkit/nsdocument/filemodificationdate.md)).

## See Also

### Handling managed objects

- [`shouldDeleteInaccessibleFaults`](shoulddeleteinaccessiblefaults.md) — A Boolean value that determines whether the context turns inaccessible faults into deleted objects.
- [`insertedObjects`](insertedobjects.md) — The set of objects that have been inserted into the context but not yet saved in a persistent store.
- [`updatedObjects`](updatedobjects.md) — The set of objects registered with the context that have uncommitted changes.
- [`deletedObjects`](deletedobjects.md) — The set of objects that will be removed from their persistent store during the next save operation.
- [`shouldHandleInaccessibleFault(_:for:triggeredByProperty:)`](shouldhandleinaccessiblefault(__for_triggeredbyproperty_)~f2a113.md) — Creates a log of the inaccessible fault.
- [`insert(_:)`](insert(__)~85d6ba.md) — Registers an object to be inserted in the context’s persistent store the next time changes are saved.
- [`delete(_:)`](delete(__)~aa49e4.md) — Specifies an object that should be removed from its persistent store when changes are committed.
- [`assign(_:to:)`](assign(__to_)~4d5a7a.md) — Specifies the store in which a newly inserted object will be saved.
- [`detectConflicts(for:)`](detectconflicts(for_)~72de1a.md) — Marks an object for conflict detection.
- [`refresh(_:mergeChanges:)`](refresh(__mergechanges_)~e662e7.md) — Updates the persistent properties of a managed object to use the latest values from the persistent store.
- [`processPendingChanges()`](processpendingchanges().md) — Forces the context to process changes to the object graph.
- [`observeValue(forKeyPath:of:change:context:)`](observevalue(forkeypath_of_change_context_)~7195e1.md) — Allows a context that has registered as an observer of a value to be notified of a change to that value.
