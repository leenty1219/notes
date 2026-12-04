---
title: "entitiesByName"
path: /documentation/coredata/nsmanagedobjectmodel/entitiesbyname
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodel/entitiesbyname
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# entitiesByName

*Instance Property*

The entities of the model, keyed by name.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var entitiesByName: [String : NSEntityDescription] { get }
```

## Discussion

Entities are instances of [`NSEntityDescription`](../nsentitydescription.md).

## See Also

### Related Documentation

- [`entity(forEntityName:in:)`](../nsentitydescription/entity(forentityname_in_)~0fe919.md) — Returns the entity with the specified name from the managed object model associated with the specified managed object context’s persistent store coordinator.

### Managing entities and configurations

- [`entities`](entities.md) — The entities in the model.
- [`configurations`](configurations.md) — All the available configuration names of the model.
- [`entities(forConfigurationName:)`](entities(forconfigurationname_)~aedee4.md) — Returns the entities of the model for a specified configuration.
- [`setEntities(_:forConfigurationName:)`](setentities(__forconfigurationname_)~8ef662.md) — Associates the specified entities with the model using the given configuration name.
