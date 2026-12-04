---
title: "buildExpression(_:)"
path: /documentation/appintents/entityquerycomparatorsbuilder/buildexpression(_:)-6v6cj
url: https://developer.apple.com/documentation/appintents/entityquerycomparatorsbuilder/buildexpression(_:)-6v6cj
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# buildExpression(_:)

*Type Method*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func buildExpression<InputType>(_ expression: ContainsComparator<Property, PropertyType, InputType, ComparatorMappingType>) -> AnyEntityQueryComparator<Entity, Subject, Property, PropertyType, ComparatorMappingType> where InputType : _IntentValue
```

## See Also

### Building query comparators

- [`buildBlock(_:)`](buildblock(__)~3ad7cd.md)
- [`AnyEntityQueryComparator`](../anyentityquerycomparator.md) — A type that erases the type information of the underlying query comparator.
- [`buildExpression(_:)`](buildexpression(__)-4g6f9~a0c0e8.md)
- [`buildExpression(_:)`](buildexpression(__)-5tlbq~e11cbf.md)
- [`buildExpression(_:)`](buildexpression(__)-8jx4k~d34788.md)
- [`EntityQueryComparator`](../entityquerycomparator.md) — The base class for all concrete entity query comparators.
