---
title: "cpuOnly"
path: /documentation/coreml/mlcomputepolicy/cpuonly
url: https://developer.apple.com/documentation/coreml/mlcomputepolicy/cpuonly
kind: property
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# cpuOnly

*Type Property*

Execute ML workloads using the CPU.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
static var cpuOnly: MLComputePolicy { get }
```

## See Also

### Compute policies

- [`cpuAndGPU`](cpuandgpu.md) — Execute ML workloads using the GPU if available, otherwise falling back to the CPU.
