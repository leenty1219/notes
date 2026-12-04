---
title: "updatedObjects"
path: /documentation/coredata/nsmanagedobjectcontext/updatedobjects
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/updatedobjects
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# updatedObjects

*Instance Property*

The set of objects registered with the context that have uncommitted changes.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var updatedObjects: Set<NSManagedObject> { get }
```

## Discussion

A managed object context does not post key-value observing notifications when the return value of `updatedObjects` changes. A context does, however, post a [`NSManagedObjectContextObjectsDidChange`](../../foundation/nsnotification/name-swift.struct/nsmanagedobjectcontextobjectsdidchange.md) notification when a change is made, and a [`NSManagedObjectContextWillSave`](../../foundation/nsnotification/name-swift.struct/nsmanagedobjectcontextwillsave.md) notification and a [`NSManagedObjectContextDidSave`](../../foundation/nsnotification/name-swift.struct/nsmanagedobjectcontextdidsave.md) notification before and after changes are committed respectively.

## See Also

### Related Documentation

- [`registeredObjects`](registeredobjects.md) — The set of registered managed objects in the context.

### Handling managed objects

- [`shouldDeleteInaccessibleFaults`](shoulddeleteinaccessiblefaults.md) — A Boolean value that determines whether the context turns inaccessible faults into deleted objects.
- [`insertedObjects`](insertedobjects.md) — The set of objects that have been inserted into the context but not yet saved in a persistent store.
- [`deletedObjects`](deletedobjects.md) — The set of objects that will be removed from their persistent store during the next save operation.
- [`shouldHandleInaccessibleFault(_:for:triggeredByProperty:)`](shouldhandleinaccessiblefault(__for_triggeredbyproperty_)~f2a113.md) — Creates a log of the inaccessible fault.
- [`insert(_:)`](insert(__)~85d6ba.md) — Registers an object to be inserted in the context’s persistent store the next time changes are saved.
- [`delete(_:)`](delete(__)~aa49e4.md) — Specifies an object that should be removed from its persistent store when changes are committed.
- [`assign(_:to:)`](assign(__to_)~4d5a7a.md) — Specifies the store in which a newly inserted object will be saved.
- [`obtainPermanentIDs(for:)`](obtainpermanentids(for_)~8dca15.md) — Converts to permanent IDs the object IDs of the objects in a given array.
- [`detectConflicts(for:)`](detectconflicts(for_)~72de1a.md) — Marks an object for conflict detection.
- [`refresh(_:mergeChanges:)`](refresh(__mergechanges_)~e662e7.md) — Updates the persistent properties of a managed object to use the latest values from the persistent store.
- [`processPendingChanges()`](processpendingchanges().md) — Forces the context to process changes to the object graph.
- [`observeValue(forKeyPath:of:change:context:)`](observevalue(forkeypath_of_change_context_)~7195e1.md) — Allows a context that has registered as an observer of a value to be notified of a change to that value.
