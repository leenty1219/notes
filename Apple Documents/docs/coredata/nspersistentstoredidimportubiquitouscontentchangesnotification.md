---
title: "NSPersistentStoreDidImportUbiquitousContentChangesNotification"
path: /documentation/coredata/nspersistentstoredidimportubiquitouscontentchangesnotification
url: https://developer.apple.com/documentation/coredata/nspersistentstoredidimportubiquitouscontentchangesnotification
kind: var
module: Core Data
platforms: "iOS 5.0+ (deprecated 10.0), iPadOS 5.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.12), visionOS 1.0+ (deprecated 1.0)"
---

# NSPersistentStoreDidImportUbiquitousContentChangesNotification

*Global Variable*

Posted after records are imported from the ubiquitous content store.

**Availability:** iOS 5.0+ (deprecated 10.0), iPadOS 5.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.12), visionOS 1.0+ (deprecated 1.0)

```occ
extern NSString * const NSPersistentStoreDidImportUbiquitousContentChangesNotification;
```

## Discussion

The notification’s `object` is set to the `NSPersistentStoreCoordinator` instance which registered the store. The notification’s `userInfo` dictionary contains the same keys as the [`NSManagedObjectContextObjectsDidChangeNotification`](nsmanagedobjectcontextobjectsdidchangenotification.md) notification ([`NSInsertedObjectsKey`](nsinsertedobjectskey.md), [`NSUpdatedObjectsKey`](nsupdatedobjectskey.md), [`NSDeletedObjectsKey`](nsdeletedobjectskey.md)), however the values are sets of [`NSManagedObjectID`](nsmanagedobjectid.md) objects rather than sets of [`NSManagedObject`](nsmanagedobject.md) objects.
