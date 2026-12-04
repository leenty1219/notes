---
title: "init(mappingTransform:)"
path: /documentation/appintents/greaterthanorequaltocomparator/init(mappingtransform:)
url: https://developer.apple.com/documentation/appintents/greaterthanorequaltocomparator/init(mappingtransform:)
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(mappingTransform:)

*Initializer*

Declares support for `Comparable` `>` comparisons between a property and user-supplied values.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init(mappingTransform: @escaping (PropertyType.UnwrappedType) -> ComparatorMappingType)
```

## Parameters

- `mappingTransform`: Closure that transforms the user-supplied value into the `ComparatorMappingType` output type.

## See Also

### Creating a comparator

- [`init(withResolvers:mappingTransform:)`](init(withresolvers_mappingtransform_)~7911fe.md) — Declares support for `Comparable` `>` comparisons between a property and user-supplied values.
- [`init(withResolvers:mappingTransform:)`](init(withresolvers_mappingtransform_)~7911fe.md) — Declares support for `Comparable` `>` comparisons between a property and user-supplied values.
