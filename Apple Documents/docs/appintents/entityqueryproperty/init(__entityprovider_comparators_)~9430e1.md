---
title: "init(_:entityProvider:comparators:)"
path: /documentation/appintents/entityqueryproperty/init(_:entityprovider:comparators:)
url: https://developer.apple.com/documentation/appintents/entityqueryproperty/init(_:entityprovider:comparators:)
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(_:entityProvider:comparators:)

*Initializer*

Initializes a EntityQueryProperty that applies to entity property at the provided keyPath.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init(_ keyPath: KeyPath<Subject, Property>, entityProvider: @escaping (Entity) -> Subject, @EntityQueryComparatorsBuilder<Entity, Subject, Property, PropertyType, ComparatorMappingType> comparators: () -> EntityQueryProperty<Entity, Subject, Property, PropertyType, ComparatorMappingType>.QueryComparators)
```

## Parameters

- `keyPath`: The keypath to the property that this EntityQueryProperty applies to. The target property type determines which comparator modifiers will be available.
- `entityProvider`: Closure which, given a `Entity` instance, returns the appropriate `Subject` instance to apply `EntityQueryComparator`s to.
- `comparators`: The set of `EntityQueryComparators` that this property supports being queried by.

## See Also

### Creating queryable properties

- [`init(_:comparators:)`](init(__comparators_)~cb5399.md) — Initializes a EntityQueryProperty that applies to entity property at the provided keyPath.
- [`EntityQueryProperty.QueryComparators`](querycomparators.md) — A type alias for the type that represents a collection of query comparators.
- [`EntityQueryComparatorsBuilder`](../entityquerycomparatorsbuilder.md) — A result builder that allows you to declaratively describe the comparators for a queryable property.
