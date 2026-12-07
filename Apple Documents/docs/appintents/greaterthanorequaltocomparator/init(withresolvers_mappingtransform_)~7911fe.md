---
title: "init(withResolvers:mappingTransform:)"
path: /documentation/appintents/greaterthanorequaltocomparator/init(withresolvers:mappingtransform:)
url: https://developer.apple.com/documentation/appintents/greaterthanorequaltocomparator/init(withresolvers:mappingtransform:)
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(withResolvers:mappingTransform:)

*Initializer*

Declares support for `Comparable` `>` comparisons between a property and user-supplied values.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init<Spec>(@ResolverSpecificationBuilder<PropertyType.UnwrappedType> withResolvers resolvers: @escaping () -> Spec, mappingTransform: @escaping (PropertyType.UnwrappedType) -> ComparatorMappingType) where Spec : ResolverSpecification
```

## Parameters

- `resolvers`: Set of `Resolver`s to apply when converting user input to the target `Value` type.
- `mappingTransform`: Closure that transforms the user-supplied value into the `ComparatorMappingType` output type.

## See Also

### Creating a comparator

- [`init(mappingTransform:)`](init(mappingtransform_)~6bf697.md) — Declares support for `Comparable` `>` comparisons between a property and user-supplied values.
- [`init(mappingTransform:)`](init(mappingtransform_)~6bf697.md) — Declares support for `Comparable` `>` comparisons between a property and user-supplied values.
