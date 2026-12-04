---
title: "MLNeuralEngineComputeDevice"
path: /documentation/coreml/mlneuralenginecomputedevice
url: https://developer.apple.com/documentation/coreml/mlneuralenginecomputedevice
kind: class
module: Core ML
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# MLNeuralEngineComputeDevice

*Class*

An object that represents a Neural Engine compute device.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
class MLNeuralEngineComputeDevice
```

## Topics

### Getting the Total Core Count

- [`totalCoreCount`](mlneuralenginecomputedevice/totalcorecount.md) — The total number of cores in the Neural Engine.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`MLComputeDeviceProtocol`](mlcomputedeviceprotocol.md) — An interface that represents a compute device type.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Compute devices

- [`MLComputeDevice`](mlcomputedevice.md) — Compute devices for framework operations.
- [`MLCPUComputeDevice`](mlcpucomputedevice.md) — An object that represents a CPU compute device.
- [`MLGPUComputeDevice`](mlgpucomputedevice.md) — An object that represents a GPU compute device.
- [`MLComputeDeviceProtocol`](mlcomputedeviceprotocol.md) — An interface that represents a compute device type.
