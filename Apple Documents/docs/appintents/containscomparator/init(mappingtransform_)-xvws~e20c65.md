---
title: "init(mappingTransform:)"
path: /documentation/appintents/containscomparator/init(mappingtransform:)-xvws
url: https://developer.apple.com/documentation/appintents/containscomparator/init(mappingtransform:)-xvws
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(mappingTransform:)

*Initializer*

Declares support for the `contains` operator between a `AttributedString` property and user-supplied values.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init(mappingTransform: @escaping (InputType) -> ComparatorMappingType) where Property : EntityProperty<AttributedString>, PropertyType == AttributedString, InputType == AttributedString
```

## Parameters

- `mappingTransform`: Closure that transforms the user-supplied value into the `ComparatorMappingType` output type.

## See Also

### Creating a comparator

- [`init(mappingTransform:)`](init(mappingtransform_)-3xuvt~bd3eaf.md) — Declares support for the `contains` operator between a `String` property and user-supplied values.
- [`init(mappingTransform:)`](init(mappingtransform_)-7rx55~885954.md) — Declares support for the `contains` operator between an optional `Array` property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](init(withresolvers_mappingtransform_)-4482k~95ea88.md) — Declares support for the `contains` operator between an `Array` property and user-supplied values.
