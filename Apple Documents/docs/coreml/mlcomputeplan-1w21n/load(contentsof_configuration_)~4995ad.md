---
title: "load(contentsOf:configuration:)"
path: /documentation/coreml/mlcomputeplan-1w21n/load(contentsof:configuration:)
url: https://developer.apple.com/documentation/coreml/mlcomputeplan-1w21n/load(contentsof:configuration:)
kind: method
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+"
---

# load(contentsOf:configuration:)

*Type Method*

Construct the compute plan of a model asynchronously given the location of its on-disk representation.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+

```swift
static func load(contentsOf url: URL, configuration: MLModelConfiguration) async throws -> MLComputePlan
```

## Parameters

- `url`: The on-disk location of the compiled model (.mlmodelc directory).
- `configuration`: The model configuration.

## Mentioned in

- [Analyzing a Core ML model’s performance in Xcode](../analyzing-a-core-ml-model-s-performance-in-xcode.md)

## See Also

### Loading a compute plan

- [`load(asset:configuration:)`](load(asset_configuration_)~c650f4.md) — Construct the compute plan of a model asynchronously given the model asset.
