---
title: "GreaterThanOrEqualToComparator"
path: /documentation/appintents/greaterthanorequaltocomparator
url: https://developer.apple.com/documentation/appintents/greaterthanorequaltocomparator
kind: class
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# GreaterThanOrEqualToComparator

*Class*

An object that determines whether the value of a comparable property is greater than or equal to the specified value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
final class GreaterThanOrEqualToComparator<Property, PropertyType, ComparatorMappingType> where Property : EntityProperty<PropertyType>, PropertyType : _IntentValue, PropertyType : Sendable, PropertyType.UnwrappedType : Comparable
```

## Topics

### Creating a comparator

- [`init(mappingTransform:)`](greaterthanorequaltocomparator/init(mappingtransform_)~6bf697.md) — Declares support for `Comparable` `>` comparisons between a property and user-supplied values.
- [`init(mappingTransform:)`](greaterthanorequaltocomparator/init(mappingtransform_)~6bf697.md) — Declares support for `Comparable` `>` comparisons between a property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](greaterthanorequaltocomparator/init(withresolvers_mappingtransform_)~7911fe.md) — Declares support for `Comparable` `>` comparisons between a property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](greaterthanorequaltocomparator/init(withresolvers_mappingtransform_)~7911fe.md) — Declares support for `Comparable` `>` comparisons between a property and user-supplied values.

## Relationships

### Inherits From

- [`EntityQueryComparator`](entityquerycomparator.md) — The base class for all concrete entity query comparators.

## See Also

### Equatable comparisons

- [`EqualToComparator`](equaltocomparator.md) — An object that determines whether the value of an equatable property is equal to the specified value.
- [`NotEqualToComparator`](notequaltocomparator.md) — An object that determines whether the value of an equatable property is not equal to the specified value.
- [`GreaterThanComparator`](greaterthancomparator.md) — An object that determines whether the value of a comparable property is greater than the specified value.
- [`LessThanComparator`](lessthancomparator.md) — An object that determines whether the value of a comparable property is less than the specified value.
- [`LessThanOrEqualToComparator`](lessthanorequaltocomparator.md) — An object that determines whether the value of a comparable property is less than or equal to the specified value.
- [`IsBetweenComparator`](isbetweencomparator.md) — This comparator is only supported for `Date` types in Shortcuts.
