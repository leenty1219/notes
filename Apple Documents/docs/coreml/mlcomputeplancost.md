---
title: "MLComputePlanCost"
path: /documentation/coreml/mlcomputeplancost
url: https://developer.apple.com/documentation/coreml/mlcomputeplancost
kind: class
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# MLComputePlanCost

*Class*

A class that represents the estimated cost of executing a layer or operation.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```occ
@interface MLComputePlanCost : NSObject
```

## Topics

### Accessing the weight

- [`weight`](mlcomputeplancost/weight.md) — The estimated workload of executing the operation over the total model execution. The value is between [0.0, 1.0].

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

## See Also

### Compute plan

- [`MLComputePlan`](mlcomputeplan-85vdw.md) — A class describing the plan for executing a model.
- [`MLComputePlanDeviceUsage`](mlcomputeplandeviceusage.md) — The anticipated compute devices to use for executing a layer or operation.
