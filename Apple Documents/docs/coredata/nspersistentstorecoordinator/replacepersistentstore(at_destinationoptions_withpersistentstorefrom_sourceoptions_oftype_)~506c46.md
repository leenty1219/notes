---
title: "replacePersistentStore(at:destinationOptions:withPersistentStoreFrom:sourceOptions:ofType:)"
path: /documentation/coredata/nspersistentstorecoordinator/replacepersistentstore(at:destinationoptions:withpersistentstorefrom:sourceoptions:oftype:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/replacepersistentstore(at:destinationoptions:withpersistentstorefrom:sourceoptions:oftype:)
kind: method
module: Core Data
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# replacePersistentStore(at:destinationOptions:withPersistentStoreFrom:sourceOptions:ofType:)

*Instance Method*

Replaces one persistent store with another.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func replacePersistentStore(at destinationURL: URL, destinationOptions: [AnyHashable : Any]? = nil, withPersistentStoreFrom sourceURL: URL, sourceOptions: [AnyHashable : Any]? = nil, ofType storeType: String) throws
```

## Parameters

- `destinationURL`: The location of the store to replace.
- `destinationOptions`: A dictionary containing key-value pairs that specify the behavior and characteristics of the store to replace. For more information, see [Store options](../store-options.md).
- `sourceURL`: The location of the store to use as the replacement.
- `sourceOptions`: A dictionary containing key-value pairs that specify the behavior and characteristics of the replacement store. For more information, see [Store options](../store-options.md).
- `storeType`: The store type of the replacement store. For possible values, see [`NSPersistentStore.StoreType`](../nspersistentstore/storetype.md).

## See Also

### Modifying a store

- [`destroyPersistentStore(at:type:options:)`](destroypersistentstore(at_type_options_)~323a9b.md) — Deletes a specific type of persistent store at the provided location.
- [`migratePersistentStore(_:to:options:type:)`](migratepersistentstore(__to_options_type_)~e6429e.md) — Changes the location and, if necessary, the store type of the specified persistent store.
- [`replacePersistentStore(at:destinationOptions:withPersistentStoreFrom:sourceOptions:type:)`](replacepersistentstore(at_destinationoptions_withpersistentstorefrom_sourceoptions_type_)~aee2e0.md) — Replaces one persistent store with another.
- [`destroyPersistentStore(at:ofType:options:)`](destroypersistentstore(at_oftype_options_)~869543.md) — Deletes a specific type of persistent store at the provided location. *(deprecated)*
- [`migratePersistentStore(_:to:options:withType:)`](migratepersistentstore(__to_options_withtype_)~8c3d2a.md) — Changes the location and, if necessary, the store type of the specified persistent store. *(deprecated)*
