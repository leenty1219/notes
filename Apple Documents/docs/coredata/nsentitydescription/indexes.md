---
title: "indexes"
path: /documentation/coredata/nsentitydescription/indexes
url: https://developer.apple.com/documentation/coredata/nsentitydescription/indexes
kind: property
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# indexes

*Instance Property*

An array of fetch index descriptions for the entity.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var indexes: [NSFetchIndexDescription] { get set }
```

## Discussion

This value doesn’t form part of the entity’s version hash, and stores that don’t natively support indexing may ignore it.

> **Important**
>
>  Set indexes last in a model. Changing an entity hierarchy in any way that affects the validity of indexes drops all existing indexes for entities in that hierarchy, such as adding or removing superentities or subentities, or adding and removing properties anywhere in the hierarchy.

## See Also

### Configuring indexes and constraints

- [`uniquenessConstraints`](uniquenessconstraints.md) — An array of arrays that contains one or more attributes with a value that must be unique over the instances of that entity.
- [`compoundIndexes`](compoundindexes.md) — The compound indexes for the entity as an array of arrays. *(deprecated)*
