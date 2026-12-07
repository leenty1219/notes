---
title: "MLComputePlanDeviceUsage"
path: /documentation/coreml/mlcomputeplandeviceusage
url: https://developer.apple.com/documentation/coreml/mlcomputeplandeviceusage
kind: class
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# MLComputePlanDeviceUsage

*Class*

The anticipated compute devices to use for executing a layer or operation.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```occ
@interface MLComputePlanDeviceUsage : NSObject
```

## Topics

### Getting the compute device

- [`preferredComputeDevice`](mlcomputeplandeviceusage/preferredcomputedevice.md) — The compute device that the framework prefers to execute the layer/operation.
- [`supportedComputeDevices`](mlcomputeplandeviceusage/supportedcomputedevices.md) — The compute devices that can execute the layer/operation.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

## See Also

### Compute plan

- [`MLComputePlan`](mlcomputeplan-85vdw.md) — A class describing the plan for executing a model.
- [`MLComputePlanCost`](mlcomputeplancost.md) — A class that represents the estimated cost of executing a layer or operation.
