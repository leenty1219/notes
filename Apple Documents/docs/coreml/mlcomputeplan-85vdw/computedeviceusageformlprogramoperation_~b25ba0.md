---
title: "computeDeviceUsageForMLProgramOperation:"
path: /documentation/coreml/mlcomputeplan-85vdw/computedeviceusageformlprogramoperation:
url: https://developer.apple.com/documentation/coreml/mlcomputeplan-85vdw/computedeviceusageformlprogramoperation:
kind: method
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# computeDeviceUsageForMLProgramOperation:

*Instance Method*

Returns The anticipated compute devices that would be used for executing an ML Program operation.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```occ
- (MLComputePlanDeviceUsage *) computeDeviceUsageForMLProgramOperation:(MLModelStructureProgramOperation *) operation;
```

## Parameters

- `operation`: An ML Program operation.

## Return Value

The anticipated compute devices that would be used for executing the operation or `nil`if the usage couldn’t be determined.

## See Also

### Getting the device usage

- [`computeDeviceUsageForNeuralNetworkLayer:`](computedeviceusageforneuralnetworklayer_~9a191a.md) — Returns the anticipated compute devices that would be used for executing a NeuralNetwork layer.
- [`MLComputePlanDeviceUsage`](../mlcomputeplandeviceusage.md) — The anticipated compute devices to use for executing a layer or operation.
