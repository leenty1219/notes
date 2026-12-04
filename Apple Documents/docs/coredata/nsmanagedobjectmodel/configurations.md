---
title: "configurations"
path: /documentation/coredata/nsmanagedobjectmodel/configurations
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodel/configurations
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# configurations

*Instance Property*

All the available configuration names of the model.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var configurations: [String] { get }
```

## See Also

### Managing entities and configurations

- [`entities`](entities.md) — The entities in the model.
- [`entitiesByName`](entitiesbyname.md) — The entities of the model, keyed by name.
- [`entities(forConfigurationName:)`](entities(forconfigurationname_)~aedee4.md) — Returns the entities of the model for a specified configuration.
- [`setEntities(_:forConfigurationName:)`](setentities(__forconfigurationname_)~8ef662.md) — Associates the specified entities with the model using the given configuration name.
