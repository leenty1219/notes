---
title: "migratePersistentStore(_:to:options:withType:)"
path: /documentation/coredata/nspersistentstorecoordinator/migratepersistentstore(_:to:options:withtype:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/migratepersistentstore(_:to:options:withtype:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# migratePersistentStore(_:to:options:withType:)

*Instance Method*

Changes the location and, if necessary, the store type of the specified persistent store.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func migratePersistentStore(_ store: NSPersistentStore, to URL: URL, options: [AnyHashable : Any]? = nil, withType storeType: String) throws -> NSPersistentStore
```

## Parameters

- `store`: A persistent store.
- `URL`: An URL object that specifies the location for the new store.
- `options`: A dictionary containing key-value pairs that specify whether the store should be read-only, and whether (for an XML store) the XML file should be validated against the DTD before it is read. For key definitions, see [Store options](../store-options.md).
- `storeType`: A string constant (such as `NSSQLiteStoreType`) that specifies the type of the new store—see [Persistent Store Types](../persistent-store-types.md).

## Return Value

If the migration is successful, the new store, otherwise `nil`.

## Discussion

This method is typically used for “Save As” operations. Performance may vary depending on the type of old and new store. For more details of the action of this method, see Persistent Store Features in [Core Data Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreData/index.html#//apple_ref/doc/uid/TP40001075).

> **Important**
>
>  After invocation of this method, the specified store is removed from the coordinator thus `store` is no longer a useful reference.

## See Also

### Related Documentation

- [`remove(_:)`](remove(__)~429b14.md) — Removes the specified persistent store from the coordinator.
- [`addPersistentStore(ofType:configurationName:at:options:)`](addpersistentstore(oftype_configurationname_at_options_)~486770.md) — Adds a specific type of persistent store at the provided location. *(deprecated)*

### Modifying a store

- [`destroyPersistentStore(at:type:options:)`](destroypersistentstore(at_type_options_)~323a9b.md) — Deletes a specific type of persistent store at the provided location.
- [`migratePersistentStore(_:to:options:type:)`](migratepersistentstore(__to_options_type_)~e6429e.md) — Changes the location and, if necessary, the store type of the specified persistent store.
- [`replacePersistentStore(at:destinationOptions:withPersistentStoreFrom:sourceOptions:type:)`](replacepersistentstore(at_destinationoptions_withpersistentstorefrom_sourceoptions_type_)~aee2e0.md) — Replaces one persistent store with another.
- [`destroyPersistentStore(at:ofType:options:)`](destroypersistentstore(at_oftype_options_)~869543.md) — Deletes a specific type of persistent store at the provided location. *(deprecated)*
- [`replacePersistentStore(at:destinationOptions:withPersistentStoreFrom:sourceOptions:ofType:)`](replacepersistentstore(at_destinationoptions_withpersistentstorefrom_sourceoptions_oftype_)~506c46.md) — Replaces one persistent store with another. *(deprecated)*
