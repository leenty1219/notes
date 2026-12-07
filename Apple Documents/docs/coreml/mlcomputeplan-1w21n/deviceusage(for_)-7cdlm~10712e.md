---
title: "deviceUsage(for:)"
path: /documentation/coreml/mlcomputeplan-1w21n/deviceusage(for:)-7cdlm
url: https://developer.apple.com/documentation/coreml/mlcomputeplan-1w21n/deviceusage(for:)-7cdlm
kind: method
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+"
---

# deviceUsage(for:)

*Instance Method*

Returns the anticipated compute devices that would be used for executing a MLProgram operation.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+

```swift
func deviceUsage(for operation: MLModelStructure.Program.Operation) -> MLComputePlan.DeviceUsage?
```

## Parameters

- `operation`: A MLProgram operation

## Return Value

The anticipated compute devices that would be used for executing the layer or `nil` if the usage couldn’t be determined.

## See Also

### Getting the device usage

- [`deviceUsage(for:)`](deviceusage(for_)~b413ee.md) — Returns the anticipated compute devices that would be used for executing a NeuralNetwork layer.
- [`deviceUsage(for:)`](deviceusage(for_)-9em1q~f2709f.md) — Returns the anticipated compute devices that would be used for executing a NeuralNetwork layer.
- [`MLComputePlan.DeviceUsage`](deviceusage.md) — The anticipated compute devices that would be used for executing a layer/operation.
