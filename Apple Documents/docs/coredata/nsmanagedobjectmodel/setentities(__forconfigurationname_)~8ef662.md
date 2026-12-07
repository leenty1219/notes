---
title: "setEntities(_:forConfigurationName:)"
path: /documentation/coredata/nsmanagedobjectmodel/setentities(_:forconfigurationname:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodel/setentities(_:forconfigurationname:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setEntities(_:forConfigurationName:)

*Instance Method*

Associates the specified entities with the model using the given configuration name.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setEntities(_ entities: [NSEntityDescription], forConfigurationName configuration: String)
```

## Parameters

- `entities`: An array of instances of `NSEntityDescription`.
- `configuration`: A name for the configuration.

## Discussion

This method raises an exception if the receiver has been used by an object graph manager.

## See Also

### Managing entities and configurations

- [`entities`](entities.md) — The entities in the model.
- [`entitiesByName`](entitiesbyname.md) — The entities of the model, keyed by name.
- [`configurations`](configurations.md) — All the available configuration names of the model.
- [`entities(forConfigurationName:)`](entities(forconfigurationname_)~aedee4.md) — Returns the entities of the model for a specified configuration.
