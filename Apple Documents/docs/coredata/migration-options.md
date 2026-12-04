---
title: "Migration options"
path: /documentation/coredata/migration-options
url: https://developer.apple.com/documentation/coredata/migration-options
kind: collectionGroup
module: Core Data
---

# Migration options

*API Collection*

The options keys that configure the migration behavior of a persistent store.

## Topics

### Constants

- [`NSIgnorePersistentStoreVersioningOption`](nsignorepersistentstoreversioningoption.md) — Key to ignore the built-in versioning provided by Core Data.
- [`NSMigratePersistentStoresAutomaticallyOption`](nsmigratepersistentstoresautomaticallyoption.md) — Key to automatically attempt to migrate versioned stores.
- [`NSInferMappingModelAutomaticallyOption`](nsinfermappingmodelautomaticallyoption.md) — Key to attempt to create the mapping model automatically.

## See Also

### Creating a persistent store coordinator

- [`init(managedObjectModel:)`](nspersistentstorecoordinator/init(managedobjectmodel_)~177e5a.md) — Creates a persistent store coordinator with the specified managed object model.
- [Store options](store-options.md) — The options keys that configure the behavior and characteristics of a persistent store.
- [Store versions](store-versions.md) — The metadata keys you use when comparing store versions.
