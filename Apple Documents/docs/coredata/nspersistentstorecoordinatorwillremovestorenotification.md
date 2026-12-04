---
title: "NSPersistentStoreCoordinatorWillRemoveStoreNotification"
path: /documentation/coredata/nspersistentstorecoordinatorwillremovestorenotification
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinatorwillremovestorenotification
kind: var
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSPersistentStoreCoordinatorWillRemoveStoreNotification

*Global Variable*

A notification that posts before a coordinator removes a store.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern NSString * const NSPersistentStoreCoordinatorWillRemoveStoreNotification;
```

## Discussion

This notification’s `object` is the changed store coordinator. The framework posts the notification to an internal thread. Don’t peform any asynchronous work or block the calling thread.

There is no `userInfo` dictionary.

## See Also

### Notifications

- [`NSPersistentStoreCoordinatorStoresDidChangeNotification`](nspersistentstorecoordinatorstoresdidchangenotification.md) — A notification that the coordinator posts after its registered stores change.
- [`NSPersistentStoreCoordinatorStoresWillChangeNotification`](nspersistentstorecoordinatorstoreswillchangenotification.md) — A notification that posts before a coordinator changes its registered stores.
