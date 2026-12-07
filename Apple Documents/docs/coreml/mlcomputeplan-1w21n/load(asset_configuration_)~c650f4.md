---
title: "load(asset:configuration:)"
path: /documentation/coreml/mlcomputeplan-1w21n/load(asset:configuration:)
url: https://developer.apple.com/documentation/coreml/mlcomputeplan-1w21n/load(asset:configuration:)
kind: method
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+"
---

# load(asset:configuration:)

*Type Method*

Construct the compute plan of a model asynchronously given the model asset.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+

```swift
static func load(asset: MLModelAsset, configuration: MLModelConfiguration) async throws -> MLComputePlan
```

## Parameters

- `asset`: The model asset.
- `configuration`: The model configuration.

## See Also

### Loading a compute plan

- [`load(contentsOf:configuration:)`](load(contentsof_configuration_)~4995ad.md) — Construct the compute plan of a model asynchronously given the location of its on-disk representation.
