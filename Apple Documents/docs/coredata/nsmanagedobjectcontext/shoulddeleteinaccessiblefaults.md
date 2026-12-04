---
title: "shouldDeleteInaccessibleFaults"
path: /documentation/coredata/nsmanagedobjectcontext/shoulddeleteinaccessiblefaults
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/shoulddeleteinaccessiblefaults
kind: property
module: Core Data
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# shouldDeleteInaccessibleFaults

*Instance Property*

A Boolean value that determines whether the context turns inaccessible faults into deleted objects.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var shouldDeleteInaccessibleFaults: Bool { get set }
```

## Discussion

Use this property to control how the context behaves when it encounters an *inaccessible fault* — an object with no underlying data in the persistent store. For example, you might fetch an object that has a to-many relationship, but then a background context deletes the related objects from the store before you traverse that relationship.

When this property is set to [`true`](../../swift/true.md), the context returns a managed object with the following characteristics:

- The object’s attributes, including scalars, nullable, and mandatory attributes are all set to `nil` or `0`.
- The object’s [`isDeleted`](../nsmanagedobject/isdeleted.md) property is set to [`true`](../../swift/true.md), which adds the object to the context’s [`deletedObjects`](deletedobjects.md) set.
- The object is exempt from validation rules, including optionality, because the object is nonexistent and the context discards it when you next call [`save()`](save().md) or [`reset()`](reset().md).

When the context returns an object with these characteristics, your app can continue running and process this object in the same way as any other deleted object.

When this property is set to [`false`](../../swift/false.md), the context throws an exception.

The default value is [`true`](../../swift/true.md).

> **Note**
>
>  You can use query generations to pin a context to a stable view of the store’s data and isolate that context from changes that other contexts or processes make. For more information, see [Accessing data when the store changes](../accessing-data-when-the-store-changes.md).

## See Also

### Handling managed objects

- [`insertedObjects`](insertedobjects.md) — The set of objects that have been inserted into the context but not yet saved in a persistent store.
- [`updatedObjects`](updatedobjects.md) — The set of objects registered with the context that have uncommitted changes.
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
