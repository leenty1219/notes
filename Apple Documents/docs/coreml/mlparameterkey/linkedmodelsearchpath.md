---
title: "linkedModelSearchPath"
path: /documentation/coreml/mlparameterkey/linkedmodelsearchpath
url: https://developer.apple.com/documentation/coreml/mlparameterkey/linkedmodelsearchpath
kind: property
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# linkedModelSearchPath

*Type Property*

The key you use to access the linked model’s search path.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class var linkedModelSearchPath: MLParameterKey { get }
```

## Discussion

The value type for the [`linkedModelSearchPath`](linkedmodelsearchpath.md) key is a [`String`](../../swift/string.md).

## See Also

### Accessing model parameters

- [`numberOfNeighbors`](numberofneighbors.md) — The key you use to access the number of neighbors that adjusts the affinity of a k-nearest-neighbor model.
- [`linkedModelFileName`](linkedmodelfilename.md) — The key you use to access the linked model’s filename.
