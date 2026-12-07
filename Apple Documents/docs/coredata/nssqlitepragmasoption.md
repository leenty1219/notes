---
title: "NSSQLitePragmasOption"
path: /documentation/coredata/nssqlitepragmasoption
url: https://developer.apple.com/documentation/coredata/nssqlitepragmasoption
kind: var
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSSQLitePragmasOption

*Global Variable*

Options key for a dictionary of SQLite pragma settings with pragma values indexed by pragma names as keys.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let NSSQLitePragmasOption: String
```

## Discussion

All pragma values must be specified as `NSString` objects. The `fullfsync` and `synchronous` pragmas control the tradeoff between write performance (write to disk speed & cache utilization) and durability (data loss/corruption sensitivity to power interruption). For more information on pragma settings, see [http://sqlite.org/pragma.html](http://sqlite.org/pragma.html).

## See Also

### Constants

- [`NSReadOnlyPersistentStoreOption`](nsreadonlypersistentstoreoption.md) — A flag that indicates whether a store is treated as read-only or not.
- [`NSValidateXMLStoreOption`](nsvalidatexmlstoreoption.md) — A flag that indicates whether an XML file should be validated with the DTD while opening.
- [`NSPersistentStoreTimeoutOption`](nspersistentstoretimeoutoption.md) — Options key that specifies the connection timeout for Core Data stores.
- [`NSSQLiteAnalyzeOption`](nssqliteanalyzeoption.md) — Option key to run an analysis of the store data to optimize indices based on statistical information when the store is added to the coordinator.
- [`NSSQLiteManualVacuumOption`](nssqlitemanualvacuumoption.md) — Option key to rebuild the store file, forcing a database wide defragmentation when the store is added to the coordinator.
- [`NSPersistentStoreFileProtectionKey`](nspersistentstorefileprotectionkey.md) — Key to represent the protection class for the persistent store.
- [`NSPersistentStoreForceDestroyOption`](nspersistentstoreforcedestroyoption.md) — A flag that indicates the coordinator destroys the store file even if the operation might be unsafe, overriding locks, if necessary.
