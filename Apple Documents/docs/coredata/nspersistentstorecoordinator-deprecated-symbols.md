---
title: "Deprecated Symbols"
path: /documentation/coredata/nspersistentstorecoordinator-deprecated-symbols
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator-deprecated-symbols
kind: collectionGroup
module: Core Data
---

# Deprecated Symbols

*API Collection*

Review unsupported symbols and their replacements.

## Topics

### Deprecated constants

- [`NSXMLExternalRecordType`](nsxmlexternalrecordtype.md) — Specifies an XML file format. *(deprecated)*
- [`NSBinaryExternalRecordType`](nsbinaryexternalrecordtype.md) — Specifies a binary file format *(deprecated)*

### Deprecated enumerations

- [`NSPersistentStoreUbiquitousTransitionType`](nspersistentstoreubiquitoustransitiontype.md) — These constants are used as the value corresponding to the [`NSPersistentStoreUbiquitousTransitionTypeKey`](nspersistentstoreubiquitoustransitiontypekey.md) in the user info dictionary of [`NSPersistentStoreCoordinatorStoresWillChangeNot... *(deprecated)*

### Deprecated type properties

- [`NSPersistentStoreDidImportUbiquitousContentChanges`](../foundation/nsnotification/name-swift.struct/nspersistentstoredidimportubiquitouscontentchanges.md) — Posted after records are imported from the ubiquitous content store. *(deprecated)*

### Deprecated type methods

- [`elementsDerived(fromExternalRecordAt:)`](nspersistentstorecoordinator/elementsderived(fromexternalrecordat_)~15b5da.md) — Returns a dictionary containing the parsed elements derived from the Spotlight external record file that is specified by the given URL. *(deprecated)*
- [`metadataForPersistentStore(with:)`](nspersistentstorecoordinator/metadataforpersistentstore(with_)~483f78.md) — Returns a dictionary that contains the metadata stored in the persistent store at the specified location. *(deprecated)*
- [`metadataForPersistentStore(ofType:at:)`](nspersistentstorecoordinator/metadataforpersistentstore(oftype_at_)~244c1f.md) — Returns a dictionary containing the metadata stored in the persistent store at a given URL. *(deprecated)*
- [`metadataForPersistentStore(ofType:at:options:)`](nspersistentstorecoordinator/metadataforpersistentstore(oftype_at_options_)~17741c.md) — Returns the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`registerStoreClass(_:forStoreType:)`](nspersistentstorecoordinator/registerstoreclass(__forstoretype_)~3d05f4.md) — Registers a persistent store subclass using the specified store type identifier. *(deprecated)*
- [`removeUbiquitousContentAndPersistentStore(at:options:)`](nspersistentstorecoordinator/removeubiquitouscontentandpersistentstore(at_options_)~48398a.md) — Deletes all ubiquitous content for all peers for the persistent store at a given URL and also delete the local store file. *(deprecated)*
- [`setMetadata(_:forPersistentStoreOfType:at:)`](nspersistentstorecoordinator/setmetadata(__forpersistentstoreoftype_at_)~d38c6c.md) — Sets the metadata for a given store. *(deprecated)*
- [`setMetadata(_:forPersistentStoreOfType:at:options:)`](nspersistentstorecoordinator/setmetadata(__forpersistentstoreoftype_at_options_)~78e999.md) — Updates the metadata of a specific type of persistent store at the provided location. *(deprecated)*

### Deprecated instance methods

- [`addPersistentStore(ofType:configurationName:at:options:)`](nspersistentstorecoordinator/addpersistentstore(oftype_configurationname_at_options_)~486770.md) — Adds a specific type of persistent store at the provided location. *(deprecated)*
- [`destroyPersistentStore(at:ofType:options:)`](nspersistentstorecoordinator/destroypersistentstore(at_oftype_options_)~869543.md) — Deletes a specific type of persistent store at the provided location. *(deprecated)*
- [`importStore(withIdentifier:fromExternalRecordsDirectoryAt:to:options:ofType:)`](nspersistentstorecoordinator/importstore(withidentifier_fromexternalrecordsdirectoryat_to_options_oftype_)~174f99.md) — Creates and populates a store with the external records found at a given URL. *(deprecated)*
- [`lock()`](nspersistentstorecoordinator/lock().md) — Attempts to acquire a lock. *(deprecated)*
- [`migratePersistentStore(_:to:options:withType:)`](nspersistentstorecoordinator/migratepersistentstore(__to_options_withtype_)~8c3d2a.md) — Changes the location and, if necessary, the store type of the specified persistent store. *(deprecated)*
- [`replacePersistentStore(at:destinationOptions:withPersistentStoreFrom:sourceOptions:ofType:)`](nspersistentstorecoordinator/replacepersistentstore(at_destinationoptions_withpersistentstorefrom_sourceoptions_oftype_)~506c46.md) — Replaces one persistent store with another. *(deprecated)*
- [`tryLock()`](nspersistentstorecoordinator/trylock().md) — Attempts to acquire a lock. *(deprecated)*
- [`unlock()`](nspersistentstorecoordinator/unlock().md) — Relinquishes a previously acquired lock. *(deprecated)*
- [`perform(_:)`](nspersistentstorecoordinator/perform(__)-7jqb~c8b83b.md) — Executes the provided closure asynchronously on the coordinator’s queue. *(deprecated)*
- [`performAndWait(_:)`](nspersistentstorecoordinator/performandwait(__)-d3kq~608edf.md) — Executes the provided closure on the coordinator’s queue and waits for it to finish. *(deprecated)*
