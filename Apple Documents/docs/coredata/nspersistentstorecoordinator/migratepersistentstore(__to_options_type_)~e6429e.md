---
title: "migratePersistentStore(_:to:options:type:)"
path: /documentation/coredata/nspersistentstorecoordinator/migratepersistentstore(_:to:options:type:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/migratepersistentstore(_:to:options:type:)
kind: method
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# migratePersistentStore(_:to:options:type:)

*Instance Method*

Changes the location and, if necessary, the store type of the specified persistent store.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
func migratePersistentStore(_ store: NSPersistentStore, to storeURL: URL, options: [AnyHashable : Any]? = nil, type storeType: NSPersistentStore.StoreType) throws -> NSPersistentStore
```

## Parameters

- `store`: The peristent store to migrate.
- `storeURL`: The location of the new persistent store.
- `options`: A dictionary containing key-value pairs that specify store behavior and characteristics. For more information, see [Store options](../store-options.md).
- `storeType`: The new store type. For possible values, see [`NSPersistentStore.StoreType`](../nspersistentstore/storetype.md).

## Discussion

Performance may vary depending on the store types of the old and new stores. Invoking this method removes the specified store from the coordinator.

## See Also

### Modifying a store

- [`destroyPersistentStore(at:type:options:)`](destroypersistentstore(at_type_options_)~323a9b.md) — Deletes a specific type of persistent store at the provided location.
- [`replacePersistentStore(at:destinationOptions:withPersistentStoreFrom:sourceOptions:type:)`](replacepersistentstore(at_destinationoptions_withpersistentstorefrom_sourceoptions_type_)~aee2e0.md) — Replaces one persistent store with another.
- [`destroyPersistentStore(at:ofType:options:)`](destroypersistentstore(at_oftype_options_)~869543.md) — Deletes a specific type of persistent store at the provided location. *(deprecated)*
- [`migratePersistentStore(_:to:options:withType:)`](migratepersistentstore(__to_options_withtype_)~8c3d2a.md) — Changes the location and, if necessary, the store type of the specified persistent store. *(deprecated)*
- [`replacePersistentStore(at:destinationOptions:withPersistentStoreFrom:sourceOptions:ofType:)`](replacepersistentstore(at_destinationoptions_withpersistentstorefrom_sourceoptions_oftype_)~506c46.md) — Replaces one persistent store with another. *(deprecated)*
