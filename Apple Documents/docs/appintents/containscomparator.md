---
title: "ContainsComparator"
path: /documentation/appintents/containscomparator
url: https://developer.apple.com/documentation/appintents/containscomparator
kind: class
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# ContainsComparator

*Class*

An object that determines whether the value of sequence property contains the specified value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
final class ContainsComparator<Property, PropertyType, InputType, ComparatorMappingType> where Property : EntityProperty<PropertyType>, PropertyType : _IntentValue, PropertyType : Sendable, InputType : _IntentValue
```

## Topics

### Creating a comparator

- [`init(mappingTransform:)`](containscomparator/init(mappingtransform_)-xvws~e20c65.md) — Declares support for the `contains` operator between a `AttributedString` property and user-supplied values.
- [`init(mappingTransform:)`](containscomparator/init(mappingtransform_)-3xuvt~bd3eaf.md) — Declares support for the `contains` operator between a `String` property and user-supplied values.
- [`init(mappingTransform:)`](containscomparator/init(mappingtransform_)-7rx55~885954.md) — Declares support for the `contains` operator between an optional `Array` property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](containscomparator/init(withresolvers_mappingtransform_)-4482k~95ea88.md) — Declares support for the `contains` operator between an `Array` property and user-supplied values.

### Initializers

- [`init(mappingTransform:)`](containscomparator/init(mappingtransform_)-7ya5~40526b.md) — Declares support for the `contains` operator between a `AttributedString?` property and user-supplied values.
- [`init(mappingTransform:)`](containscomparator/init(mappingtransform_)-9fn0e~ebaef8.md) — Declares support for the `contains` operator between a `String?` property and user-supplied values.
- [`init(mappingTransform:)`](containscomparator/init(mappingtransform_)-coon~37f209.md) — Declares support for the `contains` operator between an `Array` property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](containscomparator/init(withresolvers_mappingtransform_)-3esov~237afe.md) — Declares support for the `contains` operator between a `String` property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](containscomparator/init(withresolvers_mappingtransform_)-5j3ie~ecc7de.md) — Declares support for the `contains` operator between a `String?` property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](containscomparator/init(withresolvers_mappingtransform_)-7vx0d~85396f.md) — Declares support for the `contains` operator between an optional `Array` property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](containscomparator/init(withresolvers_mappingtransform_)-83nih~0fdd87.md) — Declares support for the `contains` operator between a `AttributedString` property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](containscomparator/init(withresolvers_mappingtransform_)-wpei~5510a4.md) — Declares support for the `contains` operator between a `AttributedString?` property and user-supplied values.

## Relationships

### Inherits From

- [`EntityQueryComparator`](entityquerycomparator.md) — The base class for all concrete entity query comparators.
