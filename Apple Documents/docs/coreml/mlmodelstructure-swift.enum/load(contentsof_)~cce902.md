---
title: "load(contentsOf:)"
path: /documentation/coreml/mlmodelstructure-swift.enum/load(contentsof:)
url: https://developer.apple.com/documentation/coreml/mlmodelstructure-swift.enum/load(contentsof:)
kind: method
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+"
---

# load(contentsOf:)

*Type Method*

Load the model structure asynchronously given the location of its on-disk representation.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+

```swift
static func load(contentsOf url: URL) async throws -> MLModelStructure
```

## Parameters

- `url`: The location of its on-disk representation (.mlmodelc directory).

## See Also

### Loading a model structure

- [`load(asset:)`](load(asset_)~448e8f.md) — Load the model structure asynchronously from the model asset.
