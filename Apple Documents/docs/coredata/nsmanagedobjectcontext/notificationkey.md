---
title: "NSManagedObjectContext.NotificationKey"
path: /documentation/coredata/nsmanagedobjectcontext/notificationkey
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/notificationkey
kind: enum
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 3.0+, macOS 10.4+, tvOS 3.0+, visionOS, watchOS 1.0+"
---

# NSManagedObjectContext.NotificationKey

*Enumeration*

Keys to access details in user info dictionaries of managed object context notifications.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 3.0+, macOS 10.4+, tvOS 3.0+, visionOS, watchOS 1.0+

```swift
enum NotificationKey
```

## Topics

### Constants

- [`NSManagedObjectContext.NotificationKey.deletedObjectIDs`](notificationkey/deletedobjectids.md) — A key for the set of deleted object identifiers.
- [`NSManagedObjectContext.NotificationKey.deletedObjects`](notificationkey/deletedobjects.md) — A key for the context’s set of deleted objects.
- [`NSManagedObjectContext.NotificationKey.insertedObjectIDs`](notificationkey/insertedobjectids.md) — A key for the set of inserted object identifiers.
- [`NSManagedObjectContext.NotificationKey.insertedObjects`](notificationkey/insertedobjects.md) — A key for the context’s set of inserted objects.
- [`NSManagedObjectContext.NotificationKey.invalidatedAllObjects`](notificationkey/invalidatedallobjects.md) — A key for the context’s set of all invalidated objects.
- [`NSManagedObjectContext.NotificationKey.invalidatedObjectIDs`](notificationkey/invalidatedobjectids.md) — A key for the set of invalidated object identifiers.
- [`NSManagedObjectContext.NotificationKey.invalidatedObjects`](notificationkey/invalidatedobjects.md) — A key for the context’s set of invalidated objects.
- [`NSManagedObjectContext.NotificationKey.queryGeneration`](notificationkey/querygeneration.md) — A key for the token that indicates which generation of the persistent store Core Data is accessing
- [`NSManagedObjectContext.NotificationKey.refreshedObjectIDs`](notificationkey/refreshedobjectids.md) — A key for the set of refreshed object identifiers.
- [`NSManagedObjectContext.NotificationKey.refreshedObjects`](notificationkey/refreshedobjects.md) — A key for the context’s set of refreshed objects.
- [`NSManagedObjectContext.NotificationKey.updatedObjectIDs`](notificationkey/updatedobjectids.md) — A key for the set of updated object identifiers.
- [`NSManagedObjectContext.NotificationKey.updatedObjects`](notificationkey/updatedobjects.md) — A key for the context’s set of updated objects.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.

## See Also

### Managing notifications

- [`didChangeObjectsNotification`](didchangeobjectsnotification.md) — A notification that posts when a context makes changes to its registered objects.
- [`NSManagedObjectContextObjectsDidChange`](../../foundation/nsnotification/name-swift.struct/nsmanagedobjectcontextobjectsdidchange.md) — A notification that posts when there are changes to context’s registered managed objects.
- [`didSaveObjectsNotification`](didsaveobjectsnotification.md) — A notification that posts after a context completes a save.
- [`NSManagedObjectContextDidSave`](../../foundation/nsnotification/name-swift.struct/nsmanagedobjectcontextdidsave.md) — A notification that posts after a context finishes writing unsaved changes.
- [`willSaveObjectsNotification`](willsaveobjectsnotification.md) — A notification that posts before a context writes pending changes to disk.
- [`NSManagedObjectContextWillSave`](../../foundation/nsnotification/name-swift.struct/nsmanagedobjectcontextwillsave.md) — A notification that posts before a context writes unsaved changes.
- [`NSInsertedObjectsKey`](../nsinsertedobjectskey.md) — A key for the set of objects that were inserted into the context.
- [`NSUpdatedObjectsKey`](../nsupdatedobjectskey.md) — A key for the set of objects that were updated.
- [`NSDeletedObjectsKey`](../nsdeletedobjectskey.md) — A key for the set of objects that were marked for deletion during the previous event.
- [`NSRefreshedObjectsKey`](../nsrefreshedobjectskey.md) — A key for the set of objects that were refreshed but were not dirtied in the scope of this context.
- [`NSInvalidatedObjectsKey`](../nsinvalidatedobjectskey.md) — A key for the set of objects that were invalidated.
- [`NSInvalidatedAllObjectsKey`](../nsinvalidatedallobjectskey.md) — A key that specifies that all objects in the context have been invalidated.
- [`didMergeChangesObjectIDsNotification`](didmergechangesobjectidsnotification.md) — A notification that posts after a context finishes merging changes from another notification.
- [`didSaveObjectIDsNotification`](didsaveobjectidsnotification.md) — A notification that posts after a context finishes saving changes to its managed objects.
