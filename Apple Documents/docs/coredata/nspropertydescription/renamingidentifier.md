---
title: "renamingIdentifier"
path: /documentation/coredata/nspropertydescription/renamingidentifier
url: https://developer.apple.com/documentation/coredata/nspropertydescription/renamingidentifier
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# renamingIdentifier

*Instance Property*

The renaming identifier for the receiver.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var renamingIdentifier: String? { get set }
```

## Discussion

This is used to resolve naming conflicts between models. When creating an entity mapping between entities in two managed object models, a source entity property and a destination entity property that share the same identifier indicate that a property mapping should be configured to migrate from the source to the destination. If unset, the identifier will return the property’s name.

## See Also

### Supporting Versioning

- [`versionHash`](versionhash.md) — The version hash for the receiver.
- [`versionHashModifier`](versionhashmodifier.md) — The version hash modifier for the receiver.
