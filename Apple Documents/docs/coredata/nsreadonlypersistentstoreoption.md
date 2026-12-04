---
title: "NSReadOnlyPersistentStoreOption"
path: /documentation/coredata/nsreadonlypersistentstoreoption
url: https://developer.apple.com/documentation/coredata/nsreadonlypersistentstoreoption
kind: var
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSReadOnlyPersistentStoreOption

*Global Variable*

A flag that indicates whether a store is treated as read-only or not.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let NSReadOnlyPersistentStoreOption: String
```

## Discussion

The default value is [`false`](../swift/false.md).

## See Also

### Constants

- [`NSValidateXMLStoreOption`](nsvalidatexmlstoreoption.md) — A flag that indicates whether an XML file should be validated with the DTD while opening.
- [`NSPersistentStoreTimeoutOption`](nspersistentstoretimeoutoption.md) — Options key that specifies the connection timeout for Core Data stores.
- [`NSSQLitePragmasOption`](nssqlitepragmasoption.md) — Options key for a dictionary of SQLite pragma settings with pragma values indexed by pragma names as keys.
- [`NSSQLiteAnalyzeOption`](nssqliteanalyzeoption.md) — Option key to run an analysis of the store data to optimize indices based on statistical information when the store is added to the coordinator.
- [`NSSQLiteManualVacuumOption`](nssqlitemanualvacuumoption.md) — Option key to rebuild the store file, forcing a database wide defragmentation when the store is added to the coordinator.
- [`NSPersistentStoreFileProtectionKey`](nspersistentstorefileprotectionkey.md) — Key to represent the protection class for the persistent store.
- [`NSPersistentStoreForceDestroyOption`](nspersistentstoreforcedestroyoption.md) — A flag that indicates the coordinator destroys the store file even if the operation might be unsafe, overriding locks, if necessary.
