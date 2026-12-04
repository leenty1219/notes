---
title: "HasPrefixComparator"
path: /documentation/appintents/hasprefixcomparator
url: https://developer.apple.com/documentation/appintents/hasprefixcomparator
kind: class
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# HasPrefixComparator

*Class*

An object that determines whether the value of a string property has the specified prefix.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
final class HasPrefixComparator<Property, PropertyType, InputType, ComparatorMappingType> where Property : EntityProperty<PropertyType>, PropertyType : _IntentValue, PropertyType : Sendable, InputType : _IntentValue
```

## Topics

### Creating a comparator

- [`init(mappingTransform:)`](hasprefixcomparator/init(mappingtransform_)-4i1bf~2cdc64.md) — Declares support for the `hasPrefix` operator between a `String` property and user-supplied values.
- [`init(mappingTransform:)`](hasprefixcomparator/init(mappingtransform_)-5kri6~e6dbbc.md) — Declares support for the `hasPrefix` operator between a `String` property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](hasprefixcomparator/init(withresolvers_mappingtransform_)-2n67a~aa7572.md) — Declares support for the `hasPrefix` operator between a `String` property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](hasprefixcomparator/init(withresolvers_mappingtransform_)-48o75~d04874.md) — Declares support for the `hasPrefix` operator between a `String` property and user-supplied values.

## Relationships

### Inherits From

- [`EntityQueryComparator`](entityquerycomparator.md) — The base class for all concrete entity query comparators.

## See Also

### String comparisons

- [`HasSuffixComparator`](hassuffixcomparator.md) — An object that determines whether the value of a string property has the specified suffix.
- [`StringComparisonOperator`](stringcomparisonoperator.md)
