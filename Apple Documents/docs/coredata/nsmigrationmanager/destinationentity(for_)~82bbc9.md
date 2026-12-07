---
title: "destinationEntity(for:)"
path: /documentation/coredata/nsmigrationmanager/destinationentity(for:)
url: https://developer.apple.com/documentation/coredata/nsmigrationmanager/destinationentity(for:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# destinationEntity(for:)

*Instance Method*

Returns the entity description for the destination entity of a given entity mapping.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func destinationEntity(for mEntity: NSEntityMapping) -> NSEntityDescription?
```

## Parameters

- `mEntity`: An entity mapping.

## Return Value

The entity description for the destination entity of `mEntity`.

## Discussion

Entity mappings do not store the actual description objects, but rather the name and version information of the entity.

## See Also

### Getting the Manager’s Configuration

- [`destinationContext`](destinationcontext.md) — The managed object context the migration manager uses for writing the destination persistent store.
- [`destinationModel`](destinationmodel.md) — The destination model for the migration manager.
- [`mappingModel`](mappingmodel.md) — The mapping model for the migration manager.
- [`sourceContext`](sourcecontext.md) — The managed object context the migration manager uses for reading the source persistent store.
- [`sourceModel`](sourcemodel.md) — The source model for the migration manager.
- [`sourceEntity(for:)`](sourceentity(for_)~cc43bc.md) — Returns the entity description for the source entity of a given entity mapping.
