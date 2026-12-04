---
title: "destroyPersistentStore(at:ofType:options:)"
path: /documentation/coredata/nspersistentstorecoordinator/destroypersistentstore(at:oftype:options:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/destroypersistentstore(at:oftype:options:)
kind: method
module: Core Data
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# destroyPersistentStore(at:ofType:options:)

*Instance Method*

Deletes a specific type of persistent store at the provided location.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func destroyPersistentStore(at url: URL, ofType storeType: String, options: [AnyHashable : Any]? = nil) throws
```

## Parameters

- `url`: The store’s location.
- `storeType`: The store type. For possible values, see [`NSPersistentStore.StoreType`](../nspersistentstore/storetype.md).
- `options`: A dictionary containing key-value pairs that specify store behavior and characteristics. For more information, see [Store options](../store-options.md).

## See Also

### Modifying a store

- [`destroyPersistentStore(at:type:options:)`](destroypersistentstore(at_type_options_)~323a9b.md) — Deletes a specific type of persistent store at the provided location.
- [`migratePersistentStore(_:to:options:type:)`](migratepersistentstore(__to_options_type_)~e6429e.md) — Changes the location and, if necessary, the store type of the specified persistent store.
- [`replacePersistentStore(at:destinationOptions:withPersistentStoreFrom:sourceOptions:type:)`](replacepersistentstore(at_destinationoptions_withpersistentstorefrom_sourceoptions_type_)~aee2e0.md) — Replaces one persistent store with another.
- [`migratePersistentStore(_:to:options:withType:)`](migratepersistentstore(__to_options_withtype_)~8c3d2a.md) — Changes the location and, if necessary, the store type of the specified persistent store. *(deprecated)*
- [`replacePersistentStore(at:destinationOptions:withPersistentStoreFrom:sourceOptions:ofType:)`](replacepersistentstore(at_destinationoptions_withpersistentstorefrom_sourceoptions_oftype_)~506c46.md) — Replaces one persistent store with another. *(deprecated)*
