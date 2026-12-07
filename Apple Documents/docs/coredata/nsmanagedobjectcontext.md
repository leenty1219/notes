---
title: "NSManagedObjectContext"
path: /documentation/coredata/nsmanagedobjectcontext
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext
kind: class
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSManagedObjectContext

*Class*

An object space to manipulate and track changes to managed objects.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
nonisolated class NSManagedObjectContext
```

## Mentioned in

- [Setting up a Core Data stack manually](setting-up-a-core-data-stack-manually.md)
- [Using Core Data in the background](using-core-data-in-the-background.md)
- [Setting up a Core Data stack](setting-up-a-core-data-stack.md)

## Overview

A context consists of a group of related model objects that represent an internally consistent view of one or more persistent stores. Changes to managed objects remain in memory in the associated context until Core Data saves that context to one or more persistent stores. A single managed object instance exists in one and only one context, but multiple copies of an object can exist in different contexts. Therefore, an object is unique to a particular context.

### Life cycle management

The context is a powerful object with a central role in the life cycle of managed objects, with responsibilities from life cycle management (including faulting) to validation, inverse relationship handling, and undo/redo. Through a context you can retrieve or “fetch” objects from a persistent store, make changes to those objects, and then either discard the changes or—again through the context—commit them back to the persistent store. The context is responsible for watching for changes in its objects and maintains an undo manager so you can have finer-grained control over undo and redo. You can insert new objects and delete ones you have fetched, and commit these modifications to the persistent store.

All objects fetched from an external store are registered in a context together with a global identifier (an instance of `NSManagedObjectID`) that’s used to uniquely identify each object to the external store.

### Parent store

Managed object contexts have a parent store from which they retrieve data representing managed objects and through which they commit changes to managed objects.

Prior to OS X v10.7 and iOS v5.0, the parent store is always a persistent store coordinator. In macOS 10.7 and later and iOS v5.0 and later, the parent store may be another managed object context. Ultimately the root of a context’s ancestry must be a persistent store coordinator. The coordinator provides the managed object model and dispatches requests to the various persistent stores containing the data.

If a context’s parent store is another managed object context, fetch and save operations are mediated by the parent context instead of a coordinator. This pattern has a number of usage scenarios, including:

- Performing background operations on a second thread or queue.
- Managing discardable edits, such as in an inspector window or view.

As the first scenario implies, a parent context can service requests from children on different threads. You cannot, therefore, use parent contexts created with the thread confinement type (see [Concurrency](nsmanagedobjectcontext.md#Concurrency)).

When you save changes in a context, the changes are only committed “one store up.” If you save a child context, changes are pushed to its parent. Changes are not saved to the persistent store until the root context is saved. (A root managed object context is one whose parent context is `nil`.) In addition, a parent does not pull changes from children before it saves. You must save a child context if you want ultimately to commit the changes.

### Notifications

A context posts notifications at various points—see [`NSManagedObjectContextObjectsDidChange`](../foundation/nsnotification/name-swift.struct/nsmanagedobjectcontextobjectsdidchange.md) for example. Typically, you should register to receive these notifications only from known contexts:

**Swift**

```swift
NotificationCenter.default.addObserver(self,
                                       selector: #selector(<#methodToCall#>),
                                       name: .NSManagedObjectContextDidSave,
                                       object: <#managedObjectContext#>)
```

**Objective-C**

```objc
[[NSNotificationCenter defaultCenter] addObserver:self
                                      selector:@selector(<#Selector name#>)
                                      name:NSManagedObjectContextDidSaveNotification
                                      object:<#A managed object context#>];
```

Several system frameworks use Core Data internally. If you register to receive these notifications from all contexts (by passing `nil` as the object parameter to a method such as [`addObserver(_:selector:name:object:)`](../foundation/notificationcenter/addobserver(__selector_name_object_)~981515.md)), then you may receive unexpected notifications that are difficult to handle.

### Concurrency

Core Data uses thread (or serialized queue) confinement to protect managed objects and managed object contexts (see [Core Data Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreData/index.html#//apple_ref/doc/uid/TP40001075)). A consequence of this is that a context assumes the default owner is the thread or queue that creates it. Don’t, therefore, initialize a context on one thread then pass it to another. Instead, pass a reference to a persistent store coordinator and have the receiving thread or queue create a new context using that. If you use [`Operation`](../foundation/operation.md), you must create the context in [`main()`](../foundation/operation/main().md) (for a serial queue) or [`start()`](../foundation/operation/start().md) (for a concurrent queue).

When you create a context you specify the concurrency type with which you’ll use it. When you create a managed object context, you have two options for its thread (queue) association:

- Private: The context creates and manages a private queue.
- Main: The context associates with the main queue and is dependent on the application’s event loop; otherwise, it’s similar to a private context. Use this type for contexts that update view controllers and other user interface elements.

You use contexts using the queue-based concurrency types in conjunction with [`perform(_:)`](nsmanagedobjectcontext/perform(__)~91d546.md) and [`performAndWait(_:)`](nsmanagedobjectcontext/performandwait(__)-ypye~3a0150.md). You group “standard” messages to send to the context within a block to pass to one of these methods. There are two exceptions:

- Setter methods on queue-based managed object contexts are thread-safe. You can invoke these methods directly on any thread.
- If your code executes on the main thread, you can invoke methods on the main queue style contexts directly instead of using the block based API.

[`perform(_:)`](nsmanagedobjectcontext/perform(__)~91d546.md) and [`performAndWait(_:)`](nsmanagedobjectcontext/performandwait(__)-ypye~3a0150.md) ensure the block operations execute on the correct queue for the context. The [`perform(_:)`](nsmanagedobjectcontext/perform(__)~91d546.md) method returns immediately and the context executes the block methods on its own thread. With the [`performAndWait(_:)`](nsmanagedobjectcontext/performandwait(__)-ypye~3a0150.md) method, the context still executes the block methods on its own thread, but the method doesn’t return until the block completes.

It’s important to appreciate that blocks execute as a distinct body of work. As soon as your block ends, anyone else can enqueue another block, undo changes, reset the context, and so on. Thus blocks may be quite large, and typically end by invoking [`save()`](nsmanagedobjectcontext/save().md).

**Swift**

```swift
var savedOK = false
managedObjectContext.performAndWait() {

    // Perform operations with the context.

    do {
        try managedObjectContext.save()
        savedOK = true
    } catch {
        print("Error saving context: \(error)")
    }
}
```

**Objective-C**

```objc
__block BOOL savedOK = NO;
[managedObjectContext performBlockAndWait:^{

    // Perform operations with the context.

    NSError *error = nil;
    if ([managedObjectContext save:&error]) {
        savedOK = YES;
    } else {
        NSLog(@"Error saving: %@", error);
    }
}];
```

You can also perform other operations, such as:

**Swift**

```swift
let fetchRequest: NSFetchRequest<Entity> = NSFetchRequest(entityName: "Entity")
var count = 0

managedObjectContext.performAndWait() {
    do {
        count = try managedObjectContext.count(for: fetchRequest)
    } catch {
        print("Error counting objects: \(error)")
    }
}

print("The fetch request would return \(count) objects")
```

**Objective-C**

```objc
NSFetchRequest *fetchRequest = [NSFetchRequest fetchRequestWithEntityName:@"Entity"];
__block NSUInteger count = 0;

[managedObjectContext performBlockAndWait:^() {
    NSError *error;
    count = [managedObjectContext countForFetchRequest:fetchRequest error:&error];
    if (count == NSNotFound) {
        NSLog(@"Error counting objects: %@", error);
    }
}];

NSLog(@"The fetch request would return %lu objects", count);
```

### Subclassing notes

You are strongly discouraged from subclassing `NSManagedObjectContext`. The change tracking and undo management mechanisms are highly optimized and hence intricate and delicate. Interposing your own additional logic that might impact [`processPendingChanges()`](nsmanagedobjectcontext/processpendingchanges().md) can have unforeseen consequences. In situations such as store migration, Core Data will create instances of `NSManagedObjectContext` for its own use. Under these circumstances, you cannot rely on any features of your custom subclass. Any `NSManagedObject` subclass must always be fully compatible with `NSManagedObjectContext` (that is, it cannot rely on features of a subclass of `NSManagedObjectContext`).

## Topics

### Creating a context

- [`init(_:)`](nsmanagedobjectcontext/init(__)~00a2b9.md) — Creates a context that uses the specified concurrency type.
- [`NSManagedObjectContext.ConcurrencyType`](nsmanagedobjectcontext/concurrencytype-swift.struct.md) — The concurrency types to use with a managed object context.
- [`init(concurrencyType:)`](nsmanagedobjectcontext/init(concurrencytype_)~a5e6b9.md) — Creates a context that uses the specified concurrency type. *(deprecated)*
- [`NSManagedObjectContextConcurrencyType`](nsmanagedobjectcontextconcurrencytype.md) — The concurrency types you can use with a managed object context.

### Configuring a context

- [`persistentStoreCoordinator`](nsmanagedobjectcontext/persistentstorecoordinator.md) — The persistent store coordinator of the context.
- [`parent`](nsmanagedobjectcontext/parent.md) — The parent of the context.
- [`name`](nsmanagedobjectcontext/name.md) — The developer-provided name of the context.
- [`userInfo`](nsmanagedobjectcontext/userinfo.md) — The user information for the context.

### Registering and fetching objects

- [`fetch(_:)`](nsmanagedobjectcontext/fetch(__)-38ys1~8337b7.md) — Returns an array of objects that meet the criteria of the specified fetch request.
- [`fetch(_:)`](nsmanagedobjectcontext/fetch(__)-4xeoz~e06852.md) — Returns an array of items of the specified type that meet the fetch request’s critieria.
- [`count(for:)`](nsmanagedobjectcontext/count(for_)-93zbm~4d263a.md) — Returns the number of objects the specified request fetches when it executes.
- [`registeredObject(for:)`](nsmanagedobjectcontext/registeredobject(for_)~c74c77.md) — Returns an object that exists in the context.
- [`object(with:)`](nsmanagedobjectcontext/object(with_)~771f00.md) — Returns either an existing object from the context or a fault that represents that object.
- [`existingObject(with:)`](nsmanagedobjectcontext/existingobject(with_)~2577e5.md) — Returns an existing object from either the context or the persistent store.
- [`registeredObjects`](nsmanagedobjectcontext/registeredobjects.md) — The set of registered managed objects in the context.
- [`count(for:)`](nsmanagedobjectcontext/count(for_)-3r91z~87afbe.md) — Returns a count of the objects the specified request fetches when it executes.
- [`execute(_:)`](nsmanagedobjectcontext/execute(__)~155e94.md) — Passes a request to the persistent store without affecting the contents of the managed object context, and returns a persistent store result.
- [`refreshAllObjects()`](nsmanagedobjectcontext/refreshallobjects().md) — Refreshes all of the registered managed objects in the context.
- [`retainsRegisteredObjects`](nsmanagedobjectcontext/retainsregisteredobjects.md) — A Boolean value that indicates whether the context keeps strong references to all registered managed objects.

### Handling managed objects

- [`shouldDeleteInaccessibleFaults`](nsmanagedobjectcontext/shoulddeleteinaccessiblefaults.md) — A Boolean value that determines whether the context turns inaccessible faults into deleted objects.
- [`insertedObjects`](nsmanagedobjectcontext/insertedobjects.md) — The set of objects that have been inserted into the context but not yet saved in a persistent store.
- [`updatedObjects`](nsmanagedobjectcontext/updatedobjects.md) — The set of objects registered with the context that have uncommitted changes.
- [`deletedObjects`](nsmanagedobjectcontext/deletedobjects.md) — The set of objects that will be removed from their persistent store during the next save operation.
- [`shouldHandleInaccessibleFault(_:for:triggeredByProperty:)`](nsmanagedobjectcontext/shouldhandleinaccessiblefault(__for_triggeredbyproperty_)~f2a113.md) — Creates a log of the inaccessible fault.
- [`insert(_:)`](nsmanagedobjectcontext/insert(__)~85d6ba.md) — Registers an object to be inserted in the context’s persistent store the next time changes are saved.
- [`delete(_:)`](nsmanagedobjectcontext/delete(__)~aa49e4.md) — Specifies an object that should be removed from its persistent store when changes are committed.
- [`assign(_:to:)`](nsmanagedobjectcontext/assign(__to_)~4d5a7a.md) — Specifies the store in which a newly inserted object will be saved.
- [`obtainPermanentIDs(for:)`](nsmanagedobjectcontext/obtainpermanentids(for_)~8dca15.md) — Converts to permanent IDs the object IDs of the objects in a given array.
- [`detectConflicts(for:)`](nsmanagedobjectcontext/detectconflicts(for_)~72de1a.md) — Marks an object for conflict detection.
- [`refresh(_:mergeChanges:)`](nsmanagedobjectcontext/refresh(__mergechanges_)~e662e7.md) — Updates the persistent properties of a managed object to use the latest values from the persistent store.
- [`processPendingChanges()`](nsmanagedobjectcontext/processpendingchanges().md) — Forces the context to process changes to the object graph.
- [`observeValue(forKeyPath:of:change:context:)`](nsmanagedobjectcontext/observevalue(forkeypath_of_change_context_)~7195e1.md) — Allows a context that has registered as an observer of a value to be notified of a change to that value.

### Managing concurrency

- [`NSManagedObjectContextQueryGenerationKey`](nsmanagedobjectcontextquerygenerationkey.md) — Constant used to reference the query generation token.
- [`mergeChanges(fromRemoteContextSave:into:)`](nsmanagedobjectcontext/mergechanges(fromremotecontextsave_into_)~5be086.md) — Handles changes from other processes or from a serialized state.
- [`automaticallyMergesChangesFromParent`](nsmanagedobjectcontext/automaticallymergeschangesfromparent.md) — A Boolean value that indicates whether the context automatically merges changes saved to its persistent store coordinator or parent context.
- [`concurrencyType`](nsmanagedobjectcontext/concurrencytype-swift.property.md) — The concurrency type for the context.
- [`mergePolicy`](nsmanagedobjectcontext/mergepolicy.md) — The merge policy of the context.
- [`queryGenerationToken`](nsmanagedobjectcontext/querygenerationtoken.md) — Returns the token associated with the query generation currently in use by this context.
- [`transactionAuthor`](nsmanagedobjectcontext/transactionauthor.md) — The author for the context that is used as an identifier in persistent history transactions.
- [`mergeChanges(fromContextDidSave:)`](nsmanagedobjectcontext/mergechanges(fromcontextdidsave_)~322d00.md) — Merges the changes specified in a given notification.
- [`setQueryGenerationFrom(_:)`](nsmanagedobjectcontext/setquerygenerationfrom(__)~9a1065.md) — Sets the query generation this context should use.

### Managing notifications

- [`didChangeObjectsNotification`](nsmanagedobjectcontext/didchangeobjectsnotification.md) — A notification that posts when a context makes changes to its registered objects.
- [`NSManagedObjectContextObjectsDidChange`](../foundation/nsnotification/name-swift.struct/nsmanagedobjectcontextobjectsdidchange.md) — A notification that posts when there are changes to context’s registered managed objects.
- [`didSaveObjectsNotification`](nsmanagedobjectcontext/didsaveobjectsnotification.md) — A notification that posts after a context completes a save.
- [`NSManagedObjectContextDidSave`](../foundation/nsnotification/name-swift.struct/nsmanagedobjectcontextdidsave.md) — A notification that posts after a context finishes writing unsaved changes.
- [`willSaveObjectsNotification`](nsmanagedobjectcontext/willsaveobjectsnotification.md) — A notification that posts before a context writes pending changes to disk.
- [`NSManagedObjectContextWillSave`](../foundation/nsnotification/name-swift.struct/nsmanagedobjectcontextwillsave.md) — A notification that posts before a context writes unsaved changes.
- [`NSInsertedObjectsKey`](nsinsertedobjectskey.md) — A key for the set of objects that were inserted into the context.
- [`NSUpdatedObjectsKey`](nsupdatedobjectskey.md) — A key for the set of objects that were updated.
- [`NSDeletedObjectsKey`](nsdeletedobjectskey.md) — A key for the set of objects that were marked for deletion during the previous event.
- [`NSRefreshedObjectsKey`](nsrefreshedobjectskey.md) — A key for the set of objects that were refreshed but were not dirtied in the scope of this context.
- [`NSInvalidatedObjectsKey`](nsinvalidatedobjectskey.md) — A key for the set of objects that were invalidated.
- [`NSInvalidatedAllObjectsKey`](nsinvalidatedallobjectskey.md) — A key that specifies that all objects in the context have been invalidated.
- [`didMergeChangesObjectIDsNotification`](nsmanagedobjectcontext/didmergechangesobjectidsnotification.md) — A notification that posts after a context finishes merging changes from another notification.
- [`didSaveObjectIDsNotification`](nsmanagedobjectcontext/didsaveobjectidsnotification.md) — A notification that posts after a context finishes saving changes to its managed objects.
- [`NSManagedObjectContext.NotificationKey`](nsmanagedobjectcontext/notificationkey.md) — Keys to access details in user info dictionaries of managed object context notifications.

### Managing unsaved and uncommitted changes

- [`save()`](nsmanagedobjectcontext/save().md) — Attempts to commit unsaved changes to registered objects to the context’s parent store.
- [`hasChanges`](nsmanagedobjectcontext/haschanges.md) — A Boolean value that indicates whether the context has uncommitted changes.

### Undoing changes

- [`undoManager`](nsmanagedobjectcontext/undomanager.md) — The object that provides undo support for the context.
- [`undo()`](nsmanagedobjectcontext/undo().md) — Sends an undo message to the context’s undo manager, asking it to reverse the latest uncommitted changes applied to objects in the object graph.
- [`redo()`](nsmanagedobjectcontext/redo().md) — Sends a redo message to the context’s undo manager, asking it to reverse the latest undo operation applied to objects in the object graph.
- [`reset()`](nsmanagedobjectcontext/reset().md) — Returns the context to its base state.
- [`rollback()`](nsmanagedobjectcontext/rollback().md) — Removes everything from the undo stack, discards all insertions and deletions, and restores updated objects to their last committed values.

### Handling delete propagation

- [`propagatesDeletesAtEndOfEvent`](nsmanagedobjectcontext/propagatesdeletesatendofevent.md) — A Boolean value that indicates whether the context propagates deletes at the end of the event in which a change was made.

### Managing the staleness interval

- [`stalenessInterval`](nsmanagedobjectcontext/stalenessinterval.md) — The maximum length of time that may have elapsed since the store previously fetched data before fulfilling a fault issues a new fetch.

### Performing block operations

- [`perform(_:)`](nsmanagedobjectcontext/perform(__)~91d546.md) — Asynchronously performs the specified closure on the context’s queue.
- [`perform(schedule:_:)`](nsmanagedobjectcontext/perform(schedule___)~7cf0ad.md) — Submits a closure to the context’s queue for asynchronous execution.
- [`performAndWait(_:)`](nsmanagedobjectcontext/performandwait(__)-ypye~3a0150.md) — Synchronously performs the specified closure on the context’s queue.
- [`performAndWait(_:)`](nsmanagedobjectcontext/performandwait(__)-6aaf1~baa768.md) — Submits a closure to the context’s queue for synchronous execution.
- [`NSManagedObjectContext.ScheduledTaskType`](nsmanagedobjectcontext/scheduledtasktype.md) — The different types of scheduled tasks.

### Deprecated

- [Deprecated symbols](nsmanagedobjectcontext-deprecated-symbols.md) — Review unsupported symbols and their replacements.

### Structures

- [`NSManagedObjectContext.DidMergeChangesAsyncMessage`](nsmanagedobjectcontext/didmergechangesasyncmessage.md) — Posted after a private queue context merges changes from another context, containing object IDs.
- [`NSManagedObjectContext.DidMergeChangesMessage`](nsmanagedobjectcontext/didmergechangesmessage.md) — Posted after a main queue context merges changes from another context, containing object IDs.
- [`NSManagedObjectContext.DidSaveMessage`](nsmanagedobjectcontext/didsavemessage.md) — Posted after a main queue context saves.
- [`NSManagedObjectContext.DidSaveObjectIDsAsyncMessage`](nsmanagedobjectcontext/didsaveobjectidsasyncmessage.md) — Posted after a private queue context saves, containing object IDs rather than full objects.
- [`NSManagedObjectContext.DidSaveObjectIDsMessage`](nsmanagedobjectcontext/didsaveobjectidsmessage.md) — Posted after a main queue context saves, containing object IDs rather than full objects.
- [`NSManagedObjectContext.ObjectsDidChangeMessage`](nsmanagedobjectcontext/objectsdidchangemessage.md) — Posted when objects in a main queue context change (inserted, updated, deleted, refreshed, or invalidated).
- [`NSManagedObjectContext.WillSaveMessage`](nsmanagedobjectcontext/willsavemessage.md) — Posted before a main queue context saves.

### Initializers

- [`init(coder:)`](nsmanagedobjectcontext/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSEditor`](../appkit/nseditor.md)
- [`NSEditorRegistration`](../appkit/nseditorregistration.md) — A set of methods that controllers can implement to enable an editor view to inform the controller when it has uncommitted changes.
- [`NSLocking`](../foundation/nslocking.md) — The elementary methods adopted by classes that define lock objects.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Object Management

- [`NSManagedObject`](nsmanagedobject.md) — The base class that all Core Data model objects inherit from.
- [`NSManagedObjectID`](nsmanagedobjectid.md) — A compact, universal identifier for a managed object.
