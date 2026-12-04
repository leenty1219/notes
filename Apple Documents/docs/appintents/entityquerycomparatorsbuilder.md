---
title: "EntityQueryComparatorsBuilder"
path: /documentation/appintents/entityquerycomparatorsbuilder
url: https://developer.apple.com/documentation/appintents/entityquerycomparatorsbuilder
kind: enum
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# EntityQueryComparatorsBuilder

*Enumeration*

A result builder that allows you to declaratively describe the comparators for a queryable property.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
@resultBuilder enum EntityQueryComparatorsBuilder<Entity, Subject, Property, PropertyType, ComparatorMappingType> where Entity : AppEntity, Subject : AppEntity, Property : EntityProperty<PropertyType>, PropertyType : _IntentValue, PropertyType : Sendable
```

## Topics

### Building query comparators

- [`buildBlock(_:)`](entityquerycomparatorsbuilder/buildblock(__)~3ad7cd.md)
- [`AnyEntityQueryComparator`](anyentityquerycomparator.md) — A type that erases the type information of the underlying query comparator.
- [`buildExpression(_:)`](entityquerycomparatorsbuilder/buildexpression(__)-4g6f9~a0c0e8.md)
- [`buildExpression(_:)`](entityquerycomparatorsbuilder/buildexpression(__)-5tlbq~e11cbf.md)
- [`buildExpression(_:)`](entityquerycomparatorsbuilder/buildexpression(__)-6v6cj~d2d9f8.md)
- [`buildExpression(_:)`](entityquerycomparatorsbuilder/buildexpression(__)-8jx4k~d34788.md)
- [`EntityQueryComparator`](entityquerycomparator.md) — The base class for all concrete entity query comparators.

## See Also

### Creating queryable properties

- [`init(_:comparators:)`](entityqueryproperty/init(__comparators_)~cb5399.md) — Initializes a EntityQueryProperty that applies to entity property at the provided keyPath.
- [`init(_:entityProvider:comparators:)`](entityqueryproperty/init(__entityprovider_comparators_)~9430e1.md) — Initializes a EntityQueryProperty that applies to entity property at the provided keyPath.
- [`EntityQueryProperty.QueryComparators`](entityqueryproperty/querycomparators.md) — A type alias for the type that represents a collection of query comparators.
