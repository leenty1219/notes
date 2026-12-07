---
title: "numberOfNeighbors"
path: /documentation/coreml/mlparameterkey/numberofneighbors
url: https://developer.apple.com/documentation/coreml/mlparameterkey/numberofneighbors
kind: property
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# numberOfNeighbors

*Type Property*

The key you use to access the number of neighbors that adjusts the affinity of a k-nearest-neighbor model.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
class var numberOfNeighbors: MLParameterKey { get }
```

## Discussion

The value type for the [`numberOfNeighbors`](numberofneighbors.md) key is an [`Int64`](../../swift/int64.md).

## See Also

### Accessing model parameters

- [`linkedModelFileName`](linkedmodelfilename.md) — The key you use to access the linked model’s filename.
- [`linkedModelSearchPath`](linkedmodelsearchpath.md) — The key you use to access the linked model’s search path.
