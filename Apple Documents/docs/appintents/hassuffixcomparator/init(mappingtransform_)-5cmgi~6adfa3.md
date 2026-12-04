---
title: "init(mappingTransform:)"
path: /documentation/appintents/hassuffixcomparator/init(mappingtransform:)-5cmgi
url: https://developer.apple.com/documentation/appintents/hassuffixcomparator/init(mappingtransform:)-5cmgi
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(mappingTransform:)

*Initializer*

Declares support for the `hasSuffix` operator between a `String?` property and user-supplied values.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init(mappingTransform: @escaping (InputType) -> ComparatorMappingType) where PropertyType : ExpressibleByNilLiteral, InputType == String, PropertyType.UnwrappedType == String
```

## Parameters

- `mappingTransform`: Closure that transforms the user-supplied value into the `ComparatorMappingType` output type.

## See Also

### Creating a comparator

- [`init(mappingTransform:)`](init(mappingtransform_)-4dp26~1a3479.md) — Declares support for the `hasSuffix` operator between a `String` property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](init(withresolvers_mappingtransform_)-5rtmw~d78c56.md) — Declares support for the `hasSuffix` operator between a `String?` property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](init(withresolvers_mappingtransform_)-7tdan~4095d3.md) — Declares support for the `hasSuffix` operator between a `String` property and user-supplied values.
