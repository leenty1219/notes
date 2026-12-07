---
title: "EntityQueryProperty.QueryComparators"
path: /documentation/appintents/entityqueryproperty/querycomparators
url: https://developer.apple.com/documentation/appintents/entityqueryproperty/querycomparators
kind: typealias
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# EntityQueryProperty.QueryComparators

*Type Alias*

A type alias for the type that represents a collection of query comparators.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
typealias QueryComparators = [AnyEntityQueryComparator<Entity, Subject, Property, PropertyType, ComparatorMappingType>]
```

## See Also

### Creating queryable properties

- [`init(_:comparators:)`](init(__comparators_)~cb5399.md) — Initializes a EntityQueryProperty that applies to entity property at the provided keyPath.
- [`init(_:entityProvider:comparators:)`](init(__entityprovider_comparators_)~9430e1.md) — Initializes a EntityQueryProperty that applies to entity property at the provided keyPath.
- [`EntityQueryComparatorsBuilder`](../entityquerycomparatorsbuilder.md) — A result builder that allows you to declaratively describe the comparators for a queryable property.
