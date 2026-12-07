---
title: "NSPersistentStoreUbiquitousTransitionTypeKey"
path: /documentation/coredata/nspersistentstoreubiquitoustransitiontypekey
url: https://developer.apple.com/documentation/coredata/nspersistentstoreubiquitoustransitiontypekey
kind: var
module: Core Data
platforms: "iOS 7.0+ (deprecated 10.0), iPadOS 7.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.12), visionOS 1.0+ (deprecated 1.0)"
---

# NSPersistentStoreUbiquitousTransitionTypeKey

*Global Variable*

**Availability:** iOS 7.0+ (deprecated 10.0), iPadOS 7.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.12), visionOS 1.0+ (deprecated 1.0)

```swift
let NSPersistentStoreUbiquitousTransitionTypeKey: String
```

## Description

In the [`NSPersistentStoreCoordinatorStoresWillChange`](../foundation/nsnotification/name-swift.struct/nspersistentstorecoordinatorstoreswillchange.md) and [`NSPersistentStoreCoordinatorStoresDidChange`](../foundation/nsnotification/name-swift.struct/nspersistentstorecoordinatorstoresdidchange.md) userInfo dictionaries, this identifies the type of event. The corresponding value is one of the [`NSPersistentStoreUbiquitousTransitionType`](nspersistentstoreubiquitoustransitiontype.md) enum values as an `NSNumber` object.

## See Also

### Constants

- [`NSAddedPersistentStoresKey`](nsaddedpersistentstoreskey.md) — Key for the array of stores that were added.
- [`NSRemovedPersistentStoresKey`](nsremovedpersistentstoreskey.md) — Key for the array of stores that were removed.
- [`NSUUIDChangedPersistentStoresKey`](nsuuidchangedpersistentstoreskey.md) — Key for an array containing the old and new stores.
- [`NSPersistentStoreConnectionPoolMaxSizeKey`](nspersistentstoreconnectionpoolmaxsizekey.md) — The maximum connection pool size to use on a store that supports concurrent request handling.
- [`NSPersistentStoreSaveConflictsErrorKey`](nspersistentstoresaveconflictserrorkey.md) — The key for the array of merge conflict objects (instances of [`NSMergeConflict`](nsmergeconflict.md)).
