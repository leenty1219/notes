---
title: "isOptional"
path: /documentation/coreml/mlfeaturedescription/isoptional
url: https://developer.apple.com/documentation/coreml/mlfeaturedescription/isoptional
kind: property
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# isOptional

*Instance Property*

A Boolean value that indicates whether this feature is optional.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var isOptional: Bool { get }
```

## Discussion

Optional values can be `nil`, for models that have inputs related to features being present or not.

## See Also

### Inspecting a feature

- [`name`](name.md) — The name of this feature.
- [`type`](type.md) — The type of this feature.
- [`MLFeatureType`](../mlfeaturetype.md) — The possible types for feature values, input features, and output features.
