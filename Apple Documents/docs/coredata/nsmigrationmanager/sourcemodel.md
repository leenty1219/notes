---
title: "sourceModel"
path: /documentation/coredata/nsmigrationmanager/sourcemodel
url: https://developer.apple.com/documentation/coredata/nsmigrationmanager/sourcemodel
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# sourceModel

*Instance Property*

The source model for the migration manager.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var sourceModel: NSManagedObjectModel { get }
```

## See Also

### Related Documentation

- [`init(sourceModel:destinationModel:)`](init(sourcemodel_destinationmodel_)~20c6a4.md) — Initializes a migration manager instance with given source and destination models.

### Getting the Manager’s Configuration

- [`destinationContext`](destinationcontext.md) — The managed object context the migration manager uses for writing the destination persistent store.
- [`destinationModel`](destinationmodel.md) — The destination model for the migration manager.
- [`mappingModel`](mappingmodel.md) — The mapping model for the migration manager.
- [`sourceContext`](sourcecontext.md) — The managed object context the migration manager uses for reading the source persistent store.
- [`destinationEntity(for:)`](destinationentity(for_)~82bbc9.md) — Returns the entity description for the destination entity of a given entity mapping.
- [`sourceEntity(for:)`](sourceentity(for_)~cc43bc.md) — Returns the entity description for the source entity of a given entity mapping.
