---
title: "MLAllComputeDevices"
path: /documentation/coreml/mlallcomputedevices
url: https://developer.apple.com/documentation/coreml/mlallcomputedevices
kind: func
module: Core ML
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# MLAllComputeDevices

*Function*

Returns an array that contains all of the compute devices that are accessible.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
extern NSArray<id<MLComputeDeviceProtocol>> *MLAllComputeDevices();
```

## See Also

### Compute devices

- [`MLCPUComputeDevice`](mlcpucomputedevice.md) — An object that represents a CPU compute device.
- [`MLGPUComputeDevice`](mlgpucomputedevice.md) — An object that represents a GPU compute device.
- [`MLNeuralEngineComputeDevice`](mlneuralenginecomputedevice.md) — An object that represents a Neural Engine compute device.
- [`MLComputeDeviceProtocol`](mlcomputedeviceprotocol.md) — An interface that represents a compute device type.
