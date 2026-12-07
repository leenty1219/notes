---
title: "init(properties:)"
path: /documentation/appintents/entityqueryproperties/init(properties:)
url: https://developer.apple.com/documentation/appintents/entityqueryproperties/init(properties:)
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(properties:)

*Initializer*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init(@EntityQueryPropertiesBuilder<Entity, ComparatorMappingType> properties: () -> [EntityQueryPropertyDeclaration<Entity, ComparatorMappingType>])
```

## See Also

### Creating the query properties

- [`EntityQueryPropertiesBuilder`](../entityquerypropertiesbuilder.md) — A result builder that allows you to declaratively describe the properties to include in a property-matched query.
