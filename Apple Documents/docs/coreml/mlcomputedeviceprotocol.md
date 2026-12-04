---
title: "MLComputeDeviceProtocol"
path: /documentation/coreml/mlcomputedeviceprotocol
url: https://developer.apple.com/documentation/coreml/mlcomputedeviceprotocol
kind: protocol
module: Core ML
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# MLComputeDeviceProtocol

*Protocol*

An interface that represents a compute device type.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
protocol MLComputeDeviceProtocol : NSObjectProtocol
```

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Conforming Types

- [`MLCPUComputeDevice`](mlcpucomputedevice.md) — An object that represents a CPU compute device.
- [`MLGPUComputeDevice`](mlgpucomputedevice.md) — An object that represents a GPU compute device.
- [`MLNeuralEngineComputeDevice`](mlneuralenginecomputedevice.md) — An object that represents a Neural Engine compute device.

## See Also

### Compute devices

- [`MLComputeDevice`](mlcomputedevice.md) — Compute devices for framework operations.
- [`MLCPUComputeDevice`](mlcpucomputedevice.md) — An object that represents a CPU compute device.
- [`MLGPUComputeDevice`](mlgpucomputedevice.md) — An object that represents a GPU compute device.
- [`MLNeuralEngineComputeDevice`](mlneuralenginecomputedevice.md) — An object that represents a Neural Engine compute device.
