---
title: "HasSuffixComparator"
path: /documentation/appintents/hassuffixcomparator
url: https://developer.apple.com/documentation/appintents/hassuffixcomparator
kind: class
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# HasSuffixComparator

*Class*

An object that determines whether the value of a string property has the specified suffix.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
final class HasSuffixComparator<Property, PropertyType, InputType, ComparatorMappingType> where Property : EntityProperty<PropertyType>, PropertyType : _IntentValue, PropertyType : Sendable, InputType : _IntentValue
```

## Topics

### Creating a comparator

- [`init(mappingTransform:)`](hassuffixcomparator/init(mappingtransform_)-4dp26~1a3479.md) — Declares support for the `hasSuffix` operator between a `String` property and user-supplied values.
- [`init(mappingTransform:)`](hassuffixcomparator/init(mappingtransform_)-5cmgi~6adfa3.md) — Declares support for the `hasSuffix` operator between a `String?` property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](hassuffixcomparator/init(withresolvers_mappingtransform_)-5rtmw~d78c56.md) — Declares support for the `hasSuffix` operator between a `String?` property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](hassuffixcomparator/init(withresolvers_mappingtransform_)-7tdan~4095d3.md) — Declares support for the `hasSuffix` operator between a `String` property and user-supplied values.

## Relationships

### Inherits From

- [`EntityQueryComparator`](entityquerycomparator.md) — The base class for all concrete entity query comparators.

## See Also

### String comparisons

- [`HasPrefixComparator`](hasprefixcomparator.md) — An object that determines whether the value of a string property has the specified prefix.
- [`StringComparisonOperator`](stringcomparisonoperator.md)
