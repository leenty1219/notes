---
title: "mappingModel"
path: /documentation/coredata/nsmigrationmanager/mappingmodel
url: https://developer.apple.com/documentation/coredata/nsmigrationmanager/mappingmodel
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# mappingModel

*Instance Property*

The mapping model for the migration manager.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var mappingModel: NSMappingModel { get }
```

## See Also

### Related Documentation

- [`migrateStore(from:sourceType:options:with:toDestinationURL:destinationType:destinationOptions:)`](migratestore(from_sourcetype_options_with_todestinationurl_destinationtype_destinationoptions_)~59ac76.md) — Migrates the store at a given source URL to the store at a given destination URL, performing all of the mappings specified in a given mapping model. *(deprecated)*

### Getting the Manager’s Configuration

- [`destinationContext`](destinationcontext.md) — The managed object context the migration manager uses for writing the destination persistent store.
- [`destinationModel`](destinationmodel.md) — The destination model for the migration manager.
- [`sourceContext`](sourcecontext.md) — The managed object context the migration manager uses for reading the source persistent store.
- [`sourceModel`](sourcemodel.md) — The source model for the migration manager.
- [`destinationEntity(for:)`](destinationentity(for_)~82bbc9.md) — Returns the entity description for the destination entity of a given entity mapping.
- [`sourceEntity(for:)`](sourceentity(for_)~cc43bc.md) — Returns the entity description for the source entity of a given entity mapping.
