---
title: "importStore(withIdentifier:fromExternalRecordsDirectoryAt:to:options:ofType:)"
path: /documentation/coredata/nspersistentstorecoordinator/importstore(withidentifier:fromexternalrecordsdirectoryat:to:options:oftype:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/importstore(withidentifier:fromexternalrecordsdirectoryat:to:options:oftype:)
kind: method
module: Core Data
platforms: "macOS 10.6+ (deprecated 10.13)"
---

# importStore(withIdentifier:fromExternalRecordsDirectoryAt:to:options:ofType:)

*Instance Method*

Creates and populates a store with the external records found at a given URL.

**Availability:** macOS 10.6+ (deprecated 10.13)

```swift
func importStore(withIdentifier storeIdentifier: String?, fromExternalRecordsDirectoryAt externalRecordsURL: URL, to destinationURL: URL, options: [AnyHashable : Any]? = nil, ofType storeType: String) throws -> NSPersistentStore
```

## Parameters

- `storeIdentifier`: The identifier for a store.

  If this value is `nil` then the method imports the records for the first store found.
- `externalRecordsURL`: The location of the directory containing external records.
- `destinationURL`: An URL object that specifies the location for the new store.

  There should be no existing store at this location, as the store will be created from scratch (appending to an existing store is not allowed).
- `options`: A dictionary containing key-value pairs that specify whether the store should be read-only, and whether (for an XML store) the XML file should be validated against the DTD before it is read. For key definitions, see [Store options](../store-options.md).
- `storeType`: A string constant (such as `NSSQLiteStoreType`) that specifies the type of the new store—see [Persistent Store Types](../persistent-store-types.md).

## Return Value

An object representing the newly-created store.

## See Also

### Related Documentation

- [`remove(_:)`](remove(__)~429b14.md) — Removes the specified persistent store from the coordinator.
- [`migratePersistentStore(_:to:options:withType:)`](migratepersistentstore(__to_options_withtype_)~8c3d2a.md) — Changes the location and, if necessary, the store type of the specified persistent store. *(deprecated)*
- [`addPersistentStore(ofType:configurationName:at:options:)`](addpersistentstore(oftype_configurationname_at_options_)~486770.md) — Adds a specific type of persistent store at the provided location. *(deprecated)*

### Deprecated instance methods

- [`addPersistentStore(ofType:configurationName:at:options:)`](addpersistentstore(oftype_configurationname_at_options_)~486770.md) — Adds a specific type of persistent store at the provided location. *(deprecated)*
- [`destroyPersistentStore(at:ofType:options:)`](destroypersistentstore(at_oftype_options_)~869543.md) — Deletes a specific type of persistent store at the provided location. *(deprecated)*
- [`lock()`](lock().md) — Attempts to acquire a lock. *(deprecated)*
- [`migratePersistentStore(_:to:options:withType:)`](migratepersistentstore(__to_options_withtype_)~8c3d2a.md) — Changes the location and, if necessary, the store type of the specified persistent store. *(deprecated)*
- [`replacePersistentStore(at:destinationOptions:withPersistentStoreFrom:sourceOptions:ofType:)`](replacepersistentstore(at_destinationoptions_withpersistentstorefrom_sourceoptions_oftype_)~506c46.md) — Replaces one persistent store with another. *(deprecated)*
- [`tryLock()`](trylock().md) — Attempts to acquire a lock. *(deprecated)*
- [`unlock()`](unlock().md) — Relinquishes a previously acquired lock. *(deprecated)*
- [`perform(_:)`](perform(__)-7jqb~c8b83b.md) — Executes the provided closure asynchronously on the coordinator’s queue. *(deprecated)*
- [`performAndWait(_:)`](performandwait(__)-d3kq~608edf.md) — Executes the provided closure on the coordinator’s queue and waits for it to finish. *(deprecated)*
