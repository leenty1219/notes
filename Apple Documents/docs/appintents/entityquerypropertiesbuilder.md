---
title: "EntityQueryPropertiesBuilder"
path: /documentation/appintents/entityquerypropertiesbuilder
url: https://developer.apple.com/documentation/appintents/entityquerypropertiesbuilder
kind: enum
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# EntityQueryPropertiesBuilder

*Enumeration*

A result builder that allows you to declaratively describe the properties to include in a property-matched query.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
@resultBuilder enum EntityQueryPropertiesBuilder<Entity, ComparatorMappingType> where Entity : AppEntity
```

## Topics

### Building queryable properties

- [`buildBlock(_:)`](entityquerypropertiesbuilder/buildblock(__)~3ad7cd.md)
- [`EntityQueryPropertyDeclaration`](entityquerypropertydeclaration.md) — An object that identifies a specific entity property and the query comparators it supports.

### Type Methods

- [`buildExpression(_:)`](entityquerypropertiesbuilder/buildexpression(__)~e4634c.md)

## See Also

### Creating the query properties

- [`init(properties:)`](entityqueryproperties/init(properties_)~bba8e9.md)
