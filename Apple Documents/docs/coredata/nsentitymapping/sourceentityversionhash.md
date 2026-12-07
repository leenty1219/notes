---
title: "sourceEntityVersionHash"
path: /documentation/coredata/nsentitymapping/sourceentityversionhash
url: https://developer.apple.com/documentation/coredata/nsentitymapping/sourceentityversionhash
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# sourceEntityVersionHash

*Instance Property*

The version hash of the source entity for the entity mapping.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var sourceEntityVersionHash: Data? { get set }
```

## Discussion

The version hash is calculated by Core Data based on the property values of the entity (see `NSEntityDescription`’s [`versionHash`](../nsentitydescription/versionhash.md) method). The `sourceEntityVersionHash` must equal the version hash of the source entity represented by the mapping.

## See Also

### Related Documentation

- [`destinationEntityVersionHash`](destinationentityversionhash.md) — The version hash for the destination entity for the entity mapping.

### Managing Source Information

- [`sourceEntityName`](sourceentityname.md) — The source entity name for the entity mapping.
- [`sourceExpression`](sourceexpression.md) — The source expression for the entity mapping.
