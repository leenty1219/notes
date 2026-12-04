---
title: "init(mappingTransform:)"
path: /documentation/appintents/hasprefixcomparator/init(mappingtransform:)-5kri6
url: https://developer.apple.com/documentation/appintents/hasprefixcomparator/init(mappingtransform:)-5kri6
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(mappingTransform:)

*Initializer*

Declares support for the `hasPrefix` operator between a `String` property and user-supplied values.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init(mappingTransform: @escaping (InputType) -> ComparatorMappingType) where PropertyType : ExpressibleByNilLiteral, InputType == String, PropertyType.UnwrappedType == String
```

## Parameters

- `mappingTransform`: Closure that transforms the user-supplied value into the `ComparatorMappingType` output type.

## See Also

### Creating a comparator

- [`init(mappingTransform:)`](init(mappingtransform_)-4i1bf~2cdc64.md) — Declares support for the `hasPrefix` operator between a `String` property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](init(withresolvers_mappingtransform_)-2n67a~aa7572.md) — Declares support for the `hasPrefix` operator between a `String` property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](init(withresolvers_mappingtransform_)-48o75~d04874.md) — Declares support for the `hasPrefix` operator between a `String` property and user-supplied values.
