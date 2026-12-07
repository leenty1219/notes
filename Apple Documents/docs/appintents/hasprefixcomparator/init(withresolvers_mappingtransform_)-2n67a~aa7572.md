---
title: "init(withResolvers:mappingTransform:)"
path: /documentation/appintents/hasprefixcomparator/init(withresolvers:mappingtransform:)-2n67a
url: https://developer.apple.com/documentation/appintents/hasprefixcomparator/init(withresolvers:mappingtransform:)-2n67a
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(withResolvers:mappingTransform:)

*Initializer*

Declares support for the `hasPrefix` operator between a `String` property and user-supplied values.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init<Spec>(@ResolverSpecificationBuilder<String.UnwrappedType> withResolvers resolvers: @escaping () -> Spec, mappingTransform: @escaping (InputType) -> ComparatorMappingType) where Property : EntityProperty<String>, PropertyType == String, InputType == String, Spec : ResolverSpecification
```

## Parameters

- `resolvers`: Set of `Resolver`s to apply when converting user input to the target `Value` type.
- `mappingTransform`: Closure that transforms the user-supplied value into the `ComparatorMappingType` output type.

## See Also

### Creating a comparator

- [`init(mappingTransform:)`](init(mappingtransform_)-4i1bf~2cdc64.md) — Declares support for the `hasPrefix` operator between a `String` property and user-supplied values.
- [`init(mappingTransform:)`](init(mappingtransform_)-5kri6~e6dbbc.md) — Declares support for the `hasPrefix` operator between a `String` property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](init(withresolvers_mappingtransform_)-48o75~d04874.md) — Declares support for the `hasPrefix` operator between a `String` property and user-supplied values.
