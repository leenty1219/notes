---
title: "deviceUsage(for:)"
path: /documentation/coreml/mlcomputeplan-1w21n/deviceusage(for:)
url: https://developer.apple.com/documentation/coreml/mlcomputeplan-1w21n/deviceusage(for:)
kind: method
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+"
---

# deviceUsage(for:)

*Instance Method*

Returns the anticipated compute devices that would be used for executing a NeuralNetwork layer.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+

```swift
func deviceUsage(for layer: MLModelStructure.NeuralNetwork.Layer) -> MLComputePlan.DeviceUsage?
```

## Parameters

- `layer`: A NeuralNetwork layer

## Return Value

The anticipated compute devices that would be used for evaluating the layer or `nil` if the usage couldn’t be determined.

## Mentioned in

- [Analyzing a Core ML model’s performance in Xcode](../analyzing-a-core-ml-model-s-performance-in-xcode.md)

## See Also

### Getting the device usage

- [`deviceUsage(for:)`](deviceusage(for_)-9em1q~f2709f.md) — Returns the anticipated compute devices that would be used for executing a NeuralNetwork layer.
- [`deviceUsage(for:)`](deviceusage(for_)-7cdlm~10712e.md) — Returns the anticipated compute devices that would be used for executing a MLProgram operation.
- [`MLComputePlan.DeviceUsage`](deviceusage.md) — The anticipated compute devices that would be used for executing a layer/operation.
