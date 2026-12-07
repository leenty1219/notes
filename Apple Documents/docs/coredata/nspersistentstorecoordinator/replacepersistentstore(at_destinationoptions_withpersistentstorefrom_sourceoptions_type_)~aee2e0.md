---
title: "replacePersistentStore(at:destinationOptions:withPersistentStoreFrom:sourceOptions:type:)"
path: /documentation/coredata/nspersistentstorecoordinator/replacepersistentstore(at:destinationoptions:withpersistentstorefrom:sourceoptions:type:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/replacepersistentstore(at:destinationoptions:withpersistentstorefrom:sourceoptions:type:)
kind: method
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# replacePersistentStore(at:destinationOptions:withPersistentStoreFrom:sourceOptions:type:)

*Instance Method*

Replaces one persistent store with another.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
func replacePersistentStore(at destinationURL: URL, destinationOptions: [AnyHashable : Any]? = nil, withPersistentStoreFrom sourceURL: URL, sourceOptions: [AnyHashable : Any]? = nil, type sourceType: NSPersistentStore.StoreType) throws
```

## Parameters

- `destinationURL`: The location of the store to replace.
- `destinationOptions`: A dictionary containing key-value pairs that specify the behavior and characteristics of the store to replace. For more information, see [Store options](../store-options.md).
- `sourceURL`: The location of the store to use as the replacement.
- `sourceOptions`: A dictionary containing key-value pairs that specify the behavior and characteristics of the replacement store. For more information, see [Store options](../store-options.md).
- `sourceType`: The store type of the replacement store. For possible values, see [`NSPersistentStore.StoreType`](../nspersistentstore/storetype.md).

## See Also

### Modifying a store

- [`destroyPersistentStore(at:type:options:)`](destroypersistentstore(at_type_options_)~323a9b.md) — Deletes a specific type of persistent store at the provided location.
- [`migratePersistentStore(_:to:options:type:)`](migratepersistentstore(__to_options_type_)~e6429e.md) — Changes the location and, if necessary, the store type of the specified persistent store.
- [`destroyPersistentStore(at:ofType:options:)`](destroypersistentstore(at_oftype_options_)~869543.md) — Deletes a specific type of persistent store at the provided location. *(deprecated)*
- [`migratePersistentStore(_:to:options:withType:)`](migratepersistentstore(__to_options_withtype_)~8c3d2a.md) — Changes the location and, if necessary, the store type of the specified persistent store. *(deprecated)*
- [`replacePersistentStore(at:destinationOptions:withPersistentStoreFrom:sourceOptions:ofType:)`](replacepersistentstore(at_destinationoptions_withpersistentstorefrom_sourceoptions_oftype_)~506c46.md) — Replaces one persistent store with another. *(deprecated)*
