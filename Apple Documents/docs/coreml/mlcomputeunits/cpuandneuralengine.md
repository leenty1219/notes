---
title: "MLComputeUnits.cpuAndNeuralEngine"
path: /documentation/coreml/mlcomputeunits/cpuandneuralengine
url: https://developer.apple.com/documentation/coreml/mlcomputeunits/cpuandneuralengine
kind: case
module: Core ML
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# MLComputeUnits.cpuAndNeuralEngine

*Case*

The option you choose to allow the model to use both the CPU and neural engine, but not the GPU.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
case cpuAndNeuralEngine
```

## See Also

### Processing Unit Configurations

- [`MLComputeUnits.all`](all.md) — The option you choose to allow the model to use all compute units available, including the neural engine.
- [`MLComputeUnits.cpuOnly`](cpuonly.md) — The option you choose to limit the model to only use the CPU.
- [`MLComputeUnits.cpuAndGPU`](cpuandgpu.md) — The option you choose to allow the model to use both the CPU and GPU, but not the neural engine.
