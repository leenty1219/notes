---
title: "AnyEntityQueryComparator"
path: /documentation/appintents/anyentityquerycomparator
url: https://developer.apple.com/documentation/appintents/anyentityquerycomparator
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# AnyEntityQueryComparator

*Structure*

A type that erases the type information of the underlying query comparator.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct AnyEntityQueryComparator<Entity, Subject, Property, PropertyType, ComparatorMappingType> where Property : EntityProperty<PropertyType>, PropertyType : _IntentValue, PropertyType : Sendable
```

## See Also

### Building query comparators

- [`buildBlock(_:)`](entityquerycomparatorsbuilder/buildblock(__)~3ad7cd.md)
- [`buildExpression(_:)`](entityquerycomparatorsbuilder/buildexpression(__)-4g6f9~a0c0e8.md)
- [`buildExpression(_:)`](entityquerycomparatorsbuilder/buildexpression(__)-5tlbq~e11cbf.md)
- [`buildExpression(_:)`](entityquerycomparatorsbuilder/buildexpression(__)-6v6cj~d2d9f8.md)
- [`buildExpression(_:)`](entityquerycomparatorsbuilder/buildexpression(__)-8jx4k~d34788.md)
- [`EntityQueryComparator`](entityquerycomparator.md) — The base class for all concrete entity query comparators.
