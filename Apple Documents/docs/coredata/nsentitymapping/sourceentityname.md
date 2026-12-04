---
title: "sourceEntityName"
path: /documentation/coredata/nsentitymapping/sourceentityname
url: https://developer.apple.com/documentation/coredata/nsentitymapping/sourceentityname
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# sourceEntityName

*Instance Property*

The source entity name for the entity mapping.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var sourceEntityName: String? { get set }
```

## Discussion

Mappings are not directly bound to entity descriptions; you can use the [`sourceEntity(for:)`](../nsmigrationmanager/sourceentity(for_)~cc43bc.md) method on the migration manager to retrieve the entity description for this entity name.

## See Also

### Related Documentation

- [Core Data Model Versioning and Data Migration Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreDataVersioning/Articles/Introduction.html#//apple_ref/doc/uid/TP40004399)
- [`destinationEntityName`](destinationentityname.md) — The destination entity name for the entity mapping.

### Managing Source Information

- [`sourceEntityVersionHash`](sourceentityversionhash.md) — The version hash of the source entity for the entity mapping.
- [`sourceExpression`](sourceexpression.md) — The source expression for the entity mapping.
