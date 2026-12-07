---
title: "IsBetweenComparator"
path: /documentation/appintents/isbetweencomparator
url: https://developer.apple.com/documentation/appintents/isbetweencomparator
kind: class
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IsBetweenComparator

*Class*

This comparator is only supported for `Date` types in Shortcuts.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
final class IsBetweenComparator<Property, PropertyType, InputType, ComparatorMappingType> where Property : EntityProperty<PropertyType>, PropertyType : _IntentValue, PropertyType : Sendable, InputType : Comparable, InputType == PropertyType.UnwrappedType
```

## Topics

### Initializers

- [`init(mappingTransform:)`](isbetweencomparator/init(mappingtransform_)~6bf697.md) — Declares support for `Between` comparisons between a property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](isbetweencomparator/init(withresolvers_mappingtransform_)~7911fe.md) — Declares support for `Between` comparisons between a property and user-supplied values.

## Relationships

### Inherits From

- [`EntityQueryComparator`](entityquerycomparator.md) — The base class for all concrete entity query comparators.

## See Also

### Equatable comparisons

- [`EqualToComparator`](equaltocomparator.md) — An object that determines whether the value of an equatable property is equal to the specified value.
- [`NotEqualToComparator`](notequaltocomparator.md) — An object that determines whether the value of an equatable property is not equal to the specified value.
- [`GreaterThanComparator`](greaterthancomparator.md) — An object that determines whether the value of a comparable property is greater than the specified value.
- [`GreaterThanOrEqualToComparator`](greaterthanorequaltocomparator.md) — An object that determines whether the value of a comparable property is greater than or equal to the specified value.
- [`LessThanComparator`](lessthancomparator.md) — An object that determines whether the value of a comparable property is less than the specified value.
- [`LessThanOrEqualToComparator`](lessthanorequaltocomparator.md) — An object that determines whether the value of a comparable property is less than or equal to the specified value.
