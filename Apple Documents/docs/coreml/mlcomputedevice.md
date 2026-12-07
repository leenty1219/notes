---
title: "MLComputeDevice"
path: /documentation/coreml/mlcomputedevice
url: https://developer.apple.com/documentation/coreml/mlcomputedevice
kind: enum
module: Core ML
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# MLComputeDevice

*Enumeration*

Compute devices for framework operations.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
enum MLComputeDevice
```

## Topics

### Device types

- [`MLComputeDevice.cpu(_:)`](mlcomputedevice/cpu(__)~1bf38e.md) — A device that represents a CPU compute device.
- [`MLComputeDevice.gpu(_:)`](mlcomputedevice/gpu(__)~1e4e84.md) — A device that represents a GPU compute device.
- [`MLComputeDevice.neuralEngine(_:)`](mlcomputedevice/neuralengine(__)~bdcd40.md) — A device that represents a Neural Engine compute device.

### Getting all devices

- [`allComputeDevices`](mlcomputedevice/allcomputedevices.md) — Returns an array that contains all of the compute devices that are accessible.

## Relationships

### Conforms To

- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Compute devices

- [`MLCPUComputeDevice`](mlcpucomputedevice.md) — An object that represents a CPU compute device.
- [`MLGPUComputeDevice`](mlgpucomputedevice.md) — An object that represents a GPU compute device.
- [`MLNeuralEngineComputeDevice`](mlneuralenginecomputedevice.md) — An object that represents a Neural Engine compute device.
- [`MLComputeDeviceProtocol`](mlcomputedeviceprotocol.md) — An interface that represents a compute device type.
