---
title: "entities(forConfigurationName:)"
path: /documentation/coredata/nsmanagedobjectmodel/entities(forconfigurationname:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodel/entities(forconfigurationname:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# entities(forConfigurationName:)

*Instance Method*

Returns the entities of the model for a specified configuration.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func entities(forConfigurationName configuration: String?) -> [NSEntityDescription]?
```

## Parameters

- `configuration`: The name of a configuration in the receiver.

## Return Value

An array containing the entities of the receiver for the configuration specified by `configuration`.

## See Also

### Managing entities and configurations

- [`entities`](entities.md) — The entities in the model.
- [`entitiesByName`](entitiesbyname.md) — The entities of the model, keyed by name.
- [`configurations`](configurations.md) — All the available configuration names of the model.
- [`setEntities(_:forConfigurationName:)`](setentities(__forconfigurationname_)~8ef662.md) — Associates the specified entities with the model using the given configuration name.
