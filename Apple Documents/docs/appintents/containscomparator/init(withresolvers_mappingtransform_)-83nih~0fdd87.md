---
title: "init(withResolvers:mappingTransform:)"
path: /documentation/appintents/containscomparator/init(withresolvers:mappingtransform:)-83nih
url: https://developer.apple.com/documentation/appintents/containscomparator/init(withresolvers:mappingtransform:)-83nih
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(withResolvers:mappingTransform:)

*Initializer*

Declares support for the `contains` operator between a `AttributedString` property and user-supplied values.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init<Spec>(@ResolverSpecificationBuilder<AttributedString.UnwrappedType> withResolvers resolvers: @escaping () -> Spec, mappingTransform: @escaping (InputType) -> ComparatorMappingType) where Property : EntityProperty<AttributedString>, PropertyType == AttributedString, InputType == AttributedString, Spec : ResolverSpecification
```

## Parameters

- `resolvers`: Set of `Resolver`s to apply when converting user input to the target `Value` type.
- `mappingTransform`: Closure that transforms the user-supplied value into the `ComparatorMappingType` output type.
