---
title: "refresh(_:mergeChanges:)"
path: /documentation/coredata/nsmanagedobjectcontext/refresh(_:mergechanges:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/refresh(_:mergechanges:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# refresh(_:mergeChanges:)

*Instance Method*

Updates the persistent properties of a managed object to use the latest values from the persistent store.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func refresh(_ object: NSManagedObject, mergeChanges flag: Bool)
```

## Parameters

- `object`: A managed object.
- `flag`: A Boolean value.

  If `flag` is [`false`](../../swift/false.md), the context discards pending changes and the managed object becomes a fault. Upon next access, the context reloads the object’s values from the persistent store or last cached state.

  If `flag` is [`true`](../../swift/true.md), the context reloads the object’s property values from the store or the cache. Then the context applies local changes over the newly loaded values. Merging the local values into `object` always succeeds, and never results in a merge conflict.

## Discussion

If you call this method before the [`stalenessInterval`](stalenessinterval.md) expires, the context reloads the data from the cache instead of fetching from the store. If `flag` is [`true`](../../swift/true.md), this method doesn’t affect any transient properties. If `flag` is [`false`](../../swift/false.md), the object disposes the value of transient properties.

You typically use this method to ensure data freshness if multiple managed object contexts share a single persistent store. You can use this method to resolve an optimistic locking failure when attempting to save.

Turning `object` into a fault by setting `flag` to [`false`](../../swift/false.md) breaks strong references to related managed objects. You can use this method to release a portion of your object graph if you want to constrain memory usage.

## See Also

### Related Documentation

- [`stalenessInterval`](stalenessinterval.md) — The maximum length of time that may have elapsed since the store previously fetched data before fulfilling a fault issues a new fetch.
- [`reset()`](reset().md) — Returns the context to its base state.

### Handling managed objects

- [`shouldDeleteInaccessibleFaults`](shoulddeleteinaccessiblefaults.md) — A Boolean value that determines whether the context turns inaccessible faults into deleted objects.
- [`insertedObjects`](insertedobjects.md) — The set of objects that have been inserted into the context but not yet saved in a persistent store.
- [`updatedObjects`](updatedobjects.md) — The set of objects registered with the context that have uncommitted changes.
- [`deletedObjects`](deletedobjects.md) — The set of objects that will be removed from their persistent store during the next save operation.
- [`shouldHandleInaccessibleFault(_:for:triggeredByProperty:)`](shouldhandleinaccessiblefault(__for_triggeredbyproperty_)~f2a113.md) — Creates a log of the inaccessible fault.
- [`insert(_:)`](insert(__)~85d6ba.md) — Registers an object to be inserted in the context’s persistent store the next time changes are saved.
- [`delete(_:)`](delete(__)~aa49e4.md) — Specifies an object that should be removed from its persistent store when changes are committed.
- [`assign(_:to:)`](assign(__to_)~4d5a7a.md) — Specifies the store in which a newly inserted object will be saved.
- [`obtainPermanentIDs(for:)`](obtainpermanentids(for_)~8dca15.md) — Converts to permanent IDs the object IDs of the objects in a given array.
- [`detectConflicts(for:)`](detectconflicts(for_)~72de1a.md) — Marks an object for conflict detection.
- [`processPendingChanges()`](processpendingchanges().md) — Forces the context to process changes to the object graph.
- [`observeValue(forKeyPath:of:change:context:)`](observevalue(forkeypath_of_change_context_)~7195e1.md) — Allows a context that has registered as an observer of a value to be notified of a change to that value.
