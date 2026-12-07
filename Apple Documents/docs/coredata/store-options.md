---
title: "Store options"
path: /documentation/coredata/store-options
url: https://developer.apple.com/documentation/coredata/store-options
kind: collectionGroup
module: Core Data
---

# Store options

*API Collection*

The options keys that configure the behavior and characteristics of a persistent store.

## Topics

### Constants

- [`NSReadOnlyPersistentStoreOption`](nsreadonlypersistentstoreoption.md) — A flag that indicates whether a store is treated as read-only or not.
- [`NSValidateXMLStoreOption`](nsvalidatexmlstoreoption.md) — A flag that indicates whether an XML file should be validated with the DTD while opening.
- [`NSPersistentStoreTimeoutOption`](nspersistentstoretimeoutoption.md) — Options key that specifies the connection timeout for Core Data stores.
- [`NSSQLitePragmasOption`](nssqlitepragmasoption.md) — Options key for a dictionary of SQLite pragma settings with pragma values indexed by pragma names as keys.
- [`NSSQLiteAnalyzeOption`](nssqliteanalyzeoption.md) — Option key to run an analysis of the store data to optimize indices based on statistical information when the store is added to the coordinator.
- [`NSSQLiteManualVacuumOption`](nssqlitemanualvacuumoption.md) — Option key to rebuild the store file, forcing a database wide defragmentation when the store is added to the coordinator.
- [`NSPersistentStoreFileProtectionKey`](nspersistentstorefileprotectionkey.md) — Key to represent the protection class for the persistent store.
- [`NSPersistentStoreForceDestroyOption`](nspersistentstoreforcedestroyoption.md) — A flag that indicates the coordinator destroys the store file even if the operation might be unsafe, overriding locks, if necessary.

### Deprecated

- [`NSExternalRecordsDirectoryOption`](nsexternalrecordsdirectoryoption.md) — Option indicating the directory where Spotlight external record files should be written to. *(deprecated)*
- [`NSExternalRecordExtensionOption`](nsexternalrecordextensionoption.md) — Option indicating the file extension to use for Spotlight external record files. *(deprecated)*
- [`NSExternalRecordsFileFormatOption`](nsexternalrecordsfileformatoption.md) — Option to specify the file format of a Spotlight external records. *(deprecated)*
- [`NSPersistentStoreUbiquitousContentNameKey`](nspersistentstoreubiquitouscontentnamekey.md) — Option to specify that a persistent store has a given name in ubiquity. *(deprecated)*
- [`NSPersistentStoreUbiquitousContentURLKey`](nspersistentstoreubiquitouscontenturlkey.md) — Option to specify the log path to use for ubiquitous content logs. *(deprecated)*
- [`NSPersistentStoreUbiquitousPeerTokenOption`](nspersistentstoreubiquitouspeertokenoption.md) — The corresponding value is an optionally specified string which will be mixed in to Core Data’s identifier for each iCloud peer. The value must be an alphanumeric string without any special characters, whitespace or punctuation. The prim... *(deprecated)*
- [`NSPersistentStoreRemoveUbiquitousMetadataOption`](nspersistentstoreremoveubiquitousmetadataoption.md) — The corresponding value is an `NSNumber` object representing a boolean that indicates whether the receiver should remove all associated ubiquity metadata from a persistent store. You typically use this option during migration or copying ... *(deprecated)*
- [`NSPersistentStoreUbiquitousContainerIdentifierKey`](nspersistentstoreubiquitouscontaineridentifierkey.md) — The a string specifying the iCloud container identifier. *(deprecated)*
- [`NSPersistentStoreRebuildFromUbiquitousContentOption`](nspersistentstorerebuildfromubiquitouscontentoption.md) — The corresponding value is an `NSNumber` object representing a boolean that indicates whether the receiver should erase the local store file and rebuild it from the iCloud data in Mobile Documents. *(deprecated)*

## See Also

### Creating a persistent store coordinator

- [`init(managedObjectModel:)`](nspersistentstorecoordinator/init(managedobjectmodel_)~177e5a.md) — Creates a persistent store coordinator with the specified managed object model.
- [Migration options](migration-options.md) — The options keys that configure the migration behavior of a persistent store.
- [Store versions](store-versions.md) — The metadata keys you use when comparing store versions.
