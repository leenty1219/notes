---
title: "NSPersistentStoreCoordinatorStoresDidChangeNotification"
path: /documentation/coredata/nspersistentstorecoordinatorstoresdidchangenotification
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinatorstoresdidchangenotification
kind: var
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSPersistentStoreCoordinatorStoresDidChangeNotification

*Global Variable*

A notification that the coordinator posts after its registered stores change.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern NSString * const NSPersistentStoreCoordinatorStoresDidChangeNotification;
```

## Discussion

This notification’s `object` is the changed store coordinator. The framework posts the notification to an internal thread. Move to a known thread before peforming any work.

The `userInfo` dictionary contains information about the added, updated, and removed persistent stores, which you access with the [`NSAddedPersistentStoresKey`](nsaddedpersistentstoreskey.md), [`NSUUIDChangedPersistentStoresKey`](nsuuidchangedpersistentstoreskey.md), and [`NSRemovedPersistentStoresKey`](nsremovedpersistentstoreskey.md) keys. Don’t capture the dictionary’s contents.

## See Also

### Notifications

- [`NSPersistentStoreCoordinatorStoresWillChangeNotification`](nspersistentstorecoordinatorstoreswillchangenotification.md) — A notification that posts before a coordinator changes its registered stores.
- [`NSPersistentStoreCoordinatorWillRemoveStoreNotification`](nspersistentstorecoordinatorwillremovestorenotification.md) — A notification that posts before a coordinator removes a store.
