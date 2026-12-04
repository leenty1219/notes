---
title: "destinationEntityName"
path: /documentation/coredata/nsentitymapping/destinationentityname
url: https://developer.apple.com/documentation/coredata/nsentitymapping/destinationentityname
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# destinationEntityName

*Instance Property*

The destination entity name for the entity mapping.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var destinationEntityName: String? { get set }
```

## Discussion

Mappings are not directly bound to entity descriptions. You can use the migration manager’s [`destinationEntity(for:)`](../nsmigrationmanager/destinationentity(for_)~82bbc9.md) method to retrieve the entity description for this entity name.

## See Also

### Related Documentation

- [`sourceEntityName`](sourceentityname.md) — The source entity name for the entity mapping.

### Managing Destination Information

- [`destinationEntityVersionHash`](destinationentityversionhash.md) — The version hash for the destination entity for the entity mapping.
