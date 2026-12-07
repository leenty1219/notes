---
title: "migrateStore(from:sourceType:options:with:toDestinationURL:destinationType:destinationOptions:)"
path: /documentation/coredata/nsmigrationmanager/migratestore(from:sourcetype:options:with:todestinationurl:destinationtype:destinationoptions:)
url: https://developer.apple.com/documentation/coredata/nsmigrationmanager/migratestore(from:sourcetype:options:with:todestinationurl:destinationtype:destinationoptions:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# migrateStore(from:sourceType:options:with:toDestinationURL:destinationType:destinationOptions:)

*Instance Method*

Migrates the store at a given source URL to the store at a given destination URL, performing all of the mappings specified in a given mapping model.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func migrateStore(from sourceURL: URL, sourceType sStoreType: String, options sOptions: [AnyHashable : Any]? = nil, with mappings: NSMappingModel?, toDestinationURL dURL: URL, destinationType dStoreType: String, destinationOptions dOptions: [AnyHashable : Any]? = nil) throws
```

## Parameters

- `sourceURL`: The location of an existing persistent store. A store must exist at this URL.
- `sStoreType`: The type of store at `sourceURL` (see [`NSPersistentStoreCoordinator`](../nspersistentstorecoordinator.md) for possible values).
- `sOptions`: A dictionary of options for the source (see [`NSPersistentStoreCoordinator`](../nspersistentstorecoordinator.md) for possible values).
- `mappings`: The mapping model to use to effect the migration.
- `dURL`: The location of the destination store.
- `dStoreType`: The type of store at `dURL` (see [`NSPersistentStoreCoordinator`](../nspersistentstorecoordinator.md) for possible values).
- `dOptions`: A dictionary of options for the destination (see [`NSPersistentStoreCoordinator`](../nspersistentstorecoordinator.md) for possible values).

## Discussion

This method performs compatibility checks on the source and destination models and the mapping model.

### Special Considerations

If a store does not exist at the destination URL (`dURL`), one is created; otherwise, the migration appends to the existing store.

## See Also

### Related Documentation

- [`cancelMigrationWithError(_:)`](cancelmigrationwitherror(__)~ee7a11.md) — Cancels the migration with a given error.

### Performing a Migration

- [`migrateStore(from:type:options:mapping:to:type:options:)`](migratestore(from_type_options_mapping_to_type_options_)~127863.md) — Migrates the source store to the destination using the specified mapping model.
