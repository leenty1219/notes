---
title: "EntityQueryComparator"
path: /documentation/appintents/entityquerycomparator
url: https://developer.apple.com/documentation/appintents/entityquerycomparator
kind: class
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# EntityQueryComparator

*Class*

The base class for all concrete entity query comparators.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
class EntityQueryComparator<Property, PropertyType, InputType, ComparatorMappingType> where Property : EntityProperty<PropertyType>, PropertyType : _IntentValue, PropertyType : Sendable, InputType : _IntentValue
```

## Overview

An entity query comparator specifies a particular query comparison that can be made against a [`EntityQueryProperty`](entityqueryproperty.md). For each query property comparator, `mappingTransform` maps the user-supplied `Value` at runtime into a `ComparatorMappingType` type of your choice.

The following example illustrates the declaration of a [`EntityQueryProperty`](entityqueryproperty.md) on a fictional `IntentPersonEntity` that allows finding entities by strict equality or prefix on the entity `firstName` property by defining its supported `EntityQueryComparator`s:

```swift
Property(\.$firstName) {
   EqualToComparator { value in
        // This is called at runtime with `value` being the user-supplied value.
        // For example, value would be: "John" when the user says:
        // "Hey Siri, find persons named John", given the appropriate mapping
        // in the application's Siri metadata.

        // This closure returns an object of type `ComparatorMappingType`. In the context of
        // a `EntityQuery`, every `EntityQueryComparator` must return the same output type,
        // which is the Query's `ComparatorMappingType`.
        return "firstName must be equal to \{value}"
   }
   HasPrefixComparator { "firstName must start with \{$0}" }
}
```

## Resolvers

Additionally, you can supply a set of [`Resolver`](resolver.md)s to fine-tune how the system will transform a user’s supplied value into into the target `Value` type.

## Relationships

### Inherited By

- [`ContainsComparator`](containscomparator.md) — An object that determines whether the value of sequence property contains the specified value.
- [`EqualToComparator`](equaltocomparator.md) — An object that determines whether the value of an equatable property is equal to the specified value.
- [`GreaterThanComparator`](greaterthancomparator.md) — An object that determines whether the value of a comparable property is greater than the specified value.
- [`GreaterThanOrEqualToComparator`](greaterthanorequaltocomparator.md) — An object that determines whether the value of a comparable property is greater than or equal to the specified value.
- [`HasPrefixComparator`](hasprefixcomparator.md) — An object that determines whether the value of a string property has the specified prefix.
- [`HasSuffixComparator`](hassuffixcomparator.md) — An object that determines whether the value of a string property has the specified suffix.
- [`IsBetweenComparator`](isbetweencomparator.md) — This comparator is only supported for `Date` types in Shortcuts.
- [`LessThanComparator`](lessthancomparator.md) — An object that determines whether the value of a comparable property is less than the specified value.
- [`LessThanOrEqualToComparator`](lessthanorequaltocomparator.md) — An object that determines whether the value of a comparable property is less than or equal to the specified value.
- [`NotEqualToComparator`](notequaltocomparator.md) — An object that determines whether the value of an equatable property is not equal to the specified value.

## See Also

### Building query comparators

- [`buildBlock(_:)`](entityquerycomparatorsbuilder/buildblock(__)~3ad7cd.md)
- [`AnyEntityQueryComparator`](anyentityquerycomparator.md) — A type that erases the type information of the underlying query comparator.
- [`buildExpression(_:)`](entityquerycomparatorsbuilder/buildexpression(__)-4g6f9~a0c0e8.md)
- [`buildExpression(_:)`](entityquerycomparatorsbuilder/buildexpression(__)-5tlbq~e11cbf.md)
- [`buildExpression(_:)`](entityquerycomparatorsbuilder/buildexpression(__)-6v6cj~d2d9f8.md)
- [`buildExpression(_:)`](entityquerycomparatorsbuilder/buildexpression(__)-8jx4k~d34788.md)
