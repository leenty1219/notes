---
title: "init(withResolvers:mappingTransform:)"
path: /documentation/appintents/containscomparator/init(withresolvers:mappingtransform:)-4482k
url: https://developer.apple.com/documentation/appintents/containscomparator/init(withresolvers:mappingtransform:)-4482k
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(withResolvers:mappingTransform:)

*Initializer*

Declares support for the `contains` operator between an `Array` property and user-supplied values.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init<Spec>(@ResolverSpecificationBuilder<PropertyType.UnwrappedType> withResolvers resolvers: @escaping () -> Spec, mappingTransform: @escaping (InputType) -> ComparatorMappingType) where PropertyType : _SequenceIntentValue, PropertyType : Sequence, InputType : Equatable, InputType == PropertyType.Element, Spec : ResolverSpecification
```

## Parameters

- `resolvers`: Set of `Resolver`s to apply when converting user input to the target `Value` type.
- `mappingTransform`: Closure that transforms the user-supplied value into the `ComparatorMappingType` output type.

## See Also

### Creating a comparator

- [`init(mappingTransform:)`](init(mappingtransform_)-xvws~e20c65.md) — Declares support for the `contains` operator between a `AttributedString` property and user-supplied values.
- [`init(mappingTransform:)`](init(mappingtransform_)-3xuvt~bd3eaf.md) — Declares support for the `contains` operator between a `String` property and user-supplied values.
- [`init(mappingTransform:)`](init(mappingtransform_)-7rx55~885954.md) — Declares support for the `contains` operator between an optional `Array` property and user-supplied values.
