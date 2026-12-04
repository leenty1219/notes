---
title: "load(asset:)"
path: /documentation/coreml/mlmodelstructure-swift.enum/load(asset:)
url: https://developer.apple.com/documentation/coreml/mlmodelstructure-swift.enum/load(asset:)
kind: method
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+"
---

# load(asset:)

*Type Method*

Load the model structure asynchronously from the model asset.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+

```swift
static func load(asset: MLModelAsset) async throws -> MLModelStructure
```

## Parameters

- `asset`: The model asset.

## See Also

### Loading a model structure

- [`load(contentsOf:)`](load(contentsof_)~cce902.md) — Load the model structure asynchronously given the location of its on-disk representation.
