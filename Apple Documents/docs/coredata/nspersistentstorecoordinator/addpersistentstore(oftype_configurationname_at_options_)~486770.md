---
title: "addPersistentStore(ofType:configurationName:at:options:)"
path: /documentation/coredata/nspersistentstorecoordinator/addpersistentstore(oftype:configurationname:at:options:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/addpersistentstore(oftype:configurationname:at:options:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# addPersistentStore(ofType:configurationName:at:options:)

*Instance Method*

Adds a specific type of persistent store at the provided location.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func addPersistentStore(ofType storeType: String, configurationName configuration: String?, at storeURL: URL?, options: [AnyHashable : Any]? = nil) throws -> NSPersistentStore
```

## Parameters

- `storeType`: A string constant (such as `NSSQLiteStoreType`) that specifies the store type—see [Persistent Store Types](../persistent-store-types.md) for possible values.
- `configuration`: The name of a configuration in the receiver’s managed object model that will be used by the new store. The configuration can be `nil`, in which case no other configurations are allowed.
- `storeURL`: The file location of the persistent store.
- `options`: A dictionary containing key-value pairs that specify whether the store should be read-only, and whether (for an XML store) the XML file should be validated against the DTD before it is read. For key definitions, see [Store options](../store-options.md) and [Migration options](../migration-options.md). This value may be `nil`.

## Return Value

The newly created store or, if an error occurs, `nil`.

## Mentioned in

- [Migrating your data model automatically](../migrating-your-data-model-automatically.md)

## See Also

### Related Documentation

- [`remove(_:)`](remove(__)~429b14.md) — Removes the specified persistent store from the coordinator.
- [`migratePersistentStore(_:to:options:withType:)`](migratepersistentstore(__to_options_withtype_)~8c3d2a.md) — Changes the location and, if necessary, the store type of the specified persistent store. *(deprecated)*
- [`importStore(withIdentifier:fromExternalRecordsDirectoryAt:to:options:ofType:)`](importstore(withidentifier_fromexternalrecordsdirectoryat_to_options_oftype_)~174f99.md) — Creates and populates a store with the external records found at a given URL. *(deprecated)*

### Adding or removing a store

- [`addPersistentStore(type:configuration:at:options:)`](addpersistentstore(type_configuration_at_options_)~633fea.md) — Adds a specific type of persistent store at the provided location.
- [`addPersistentStore(with:completionHandler:)`](addpersistentstore(with_completionhandler_)~10146a.md) — Adds a persistent store using the provided description.
- [`remove(_:)`](remove(__)~429b14.md) — Removes the specified persistent store from the coordinator.
