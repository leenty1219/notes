---
title: "entities"
path: /documentation/coredata/nsmanagedobjectmodel/entities
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodel/entities
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# entities

*Instance Property*

The entities in the model.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var entities: [NSEntityDescription] { get set }
```

## Discussion

Entities are instances of [`NSEntityDescription`](../nsentitydescription.md).

### Special Considerations

Setting the entities for an object model raises an exception if the object model has been used by an object graph manager.

## See Also

### Managing entities and configurations

- [`entitiesByName`](entitiesbyname.md) — The entities of the model, keyed by name.
- [`configurations`](configurations.md) — All the available configuration names of the model.
- [`entities(forConfigurationName:)`](entities(forconfigurationname_)~aedee4.md) — Returns the entities of the model for a specified configuration.
- [`setEntities(_:forConfigurationName:)`](setentities(__forconfigurationname_)~8ef662.md) — Associates the specified entities with the model using the given configuration name.
