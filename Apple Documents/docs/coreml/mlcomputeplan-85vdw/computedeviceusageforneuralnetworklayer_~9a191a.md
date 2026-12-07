---
title: "computeDeviceUsageForNeuralNetworkLayer:"
path: /documentation/coreml/mlcomputeplan-85vdw/computedeviceusageforneuralnetworklayer:
url: https://developer.apple.com/documentation/coreml/mlcomputeplan-85vdw/computedeviceusageforneuralnetworklayer:
kind: method
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# computeDeviceUsageForNeuralNetworkLayer:

*Instance Method*

Returns the anticipated compute devices that would be used for executing a NeuralNetwork layer.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```occ
- (MLComputePlanDeviceUsage *) computeDeviceUsageForNeuralNetworkLayer:(MLModelStructureNeuralNetworkLayer *) layer;
```

## Parameters

- `layer`: A NeuralNetwork layer.

## Return Value

The anticipated compute devices that would be used for executing the layer or `nil` if the usage couldn’t be determined.

## See Also

### Getting the device usage

- [`computeDeviceUsageForMLProgramOperation:`](computedeviceusageformlprogramoperation_~b25ba0.md) — Returns The anticipated compute devices that would be used for executing an ML Program operation.
- [`MLComputePlanDeviceUsage`](../mlcomputeplandeviceusage.md) — The anticipated compute devices to use for executing a layer or operation.
