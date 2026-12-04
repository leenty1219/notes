---
title: "destinationContext"
path: /documentation/coredata/nsmigrationmanager/destinationcontext
url: https://developer.apple.com/documentation/coredata/nsmigrationmanager/destinationcontext
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# destinationContext

*Instance Property*

The managed object context the migration manager uses for writing the destination persistent store.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var destinationContext: NSManagedObjectContext { get }
```

## Discussion

This context is created on demand as part of the initialization of the Core Data stacks used for migration.

## See Also

### Getting the Manager’s Configuration

- [`destinationModel`](destinationmodel.md) — The destination model for the migration manager.
- [`mappingModel`](mappingmodel.md) — The mapping model for the migration manager.
- [`sourceContext`](sourcecontext.md) — The managed object context the migration manager uses for reading the source persistent store.
- [`sourceModel`](sourcemodel.md) — The source model for the migration manager.
- [`destinationEntity(for:)`](destinationentity(for_)~82bbc9.md) — Returns the entity description for the destination entity of a given entity mapping.
- [`sourceEntity(for:)`](sourceentity(for_)~cc43bc.md) — Returns the entity description for the source entity of a given entity mapping.
