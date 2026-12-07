---
title: "MLComputeUnits"
path: /documentation/coreml/mlcomputeunits
url: https://developer.apple.com/documentation/coreml/mlcomputeunits
kind: enum
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# MLComputeUnits

*Enumeration*

The set of processing-unit configurations the model can use to make predictions.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
enum MLComputeUnits
```

## Overview

Use this enumeration to set or inspect the processing units you allow a model to use when it makes a prediction.

Use `all` to allow the OS to select the best processing unit to use (including the neural engine, if available).

Use [`MLComputeUnits.cpuOnly`](mlcomputeunits/cpuonly.md) to restrict the model to the CPU, if your app might run in the background or runs other GPU intensive tasks.

## Topics

### Processing Unit Configurations

- [`MLComputeUnits.all`](mlcomputeunits/all.md) — The option you choose to allow the model to use all compute units available, including the neural engine.
- [`MLComputeUnits.cpuOnly`](mlcomputeunits/cpuonly.md) — The option you choose to limit the model to only use the CPU.
- [`MLComputeUnits.cpuAndGPU`](mlcomputeunits/cpuandgpu.md) — The option you choose to allow the model to use both the CPU and GPU, but not the neural engine.
- [`MLComputeUnits.cpuAndNeuralEngine`](mlcomputeunits/cpuandneuralengine.md) — The option you choose to allow the model to use both the CPU and neural engine, but not the GPU.

### Creating compute units

- [`init(rawValue:)`](mlcomputeunits/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Allowing access to processing units

- [`computeUnits`](mlmodelconfiguration/computeunits.md) — The processing unit or units the model uses to make predictions.
