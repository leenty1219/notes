---
title: "init(sourceModel:destinationModel:)"
path: /documentation/coredata/nsmigrationmanager/init(sourcemodel:destinationmodel:)
url: https://developer.apple.com/documentation/coredata/nsmigrationmanager/init(sourcemodel:destinationmodel:)
kind: init
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(sourceModel:destinationModel:)

*Initializer*

Initializes a migration manager instance with given source and destination models.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init(sourceModel: NSManagedObjectModel, destinationModel: NSManagedObjectModel)
```

## Parameters

- `sourceModel`: The source managed object model for the migration manager.
- `destinationModel`: The destination managed object model for the migration manager.

## Return Value

A migration manager instance initialized to migrate data in a store that uses `sourceModel` to a store that uses `destinationModel`.

## Discussion

You specify the mapping model in the migration method,  [`migrateStore(from:sourceType:options:with:toDestinationURL:destinationType:destinationOptions:)`](migratestore(from_sourcetype_options_with_todestinationurl_destinationtype_destinationoptions_)~59ac76.md).

### Special Considerations

This is the designated initializer for `NSMigrationManager`.

Although validation of the models is performed during [`migrateStore(from:sourceType:options:with:toDestinationURL:destinationType:destinationOptions:)`](migratestore(from_sourcetype_options_with_todestinationurl_destinationtype_destinationoptions_)~59ac76.md), as with `NSPersistentStoreCoordinator` once models are added to the migration manager they are immutable and cannot be altered.

## See Also

### Related Documentation

- [`destinationModel`](destinationmodel.md) — The destination model for the migration manager.
- [`mappingModel`](mappingmodel.md) — The mapping model for the migration manager.
- [`sourceModel`](sourcemodel.md) — The source model for the migration manager.
- [`migrateStore(from:sourceType:options:with:toDestinationURL:destinationType:destinationOptions:)`](migratestore(from_sourcetype_options_with_todestinationurl_destinationtype_destinationoptions_)~59ac76.md) — Migrates the store at a given source URL to the store at a given destination URL, performing all of the mappings specified in a given mapping model. *(deprecated)*
- [Core Data Model Versioning and Data Migration Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreDataVersioning/Articles/Introduction.html#//apple_ref/doc/uid/TP40004399)
