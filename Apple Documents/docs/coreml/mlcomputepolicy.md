---
title: "MLComputePolicy"
path: /documentation/coreml/mlcomputepolicy
url: https://developer.apple.com/documentation/coreml/mlcomputepolicy
kind: struct
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# MLComputePolicy

*Structure*

The compute policy determining what compute device, or compute devices, to execute ML workloads on.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct MLComputePolicy
```

## Topics

### Compute policies

- [`cpuAndGPU`](mlcomputepolicy/cpuandgpu.md) — Execute ML workloads using the GPU if available, otherwise falling back to the CPU.
- [`cpuOnly`](mlcomputepolicy/cpuonly.md) — Execute ML workloads using the CPU.

### Creating a compute policy

- [`init(_:)`](mlcomputepolicy/init(__)~00a2b9.md) — Creates a new compute policy using the given compute units.

### Default Implementations

- [CustomReflectable Implementations](mlcomputepolicy/customreflectable-implementations.md)
- [CustomStringConvertible Implementations](mlcomputepolicy/customstringconvertible-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Compute plan

- [`MLComputePlan`](mlcomputeplan-1w21n.md) — A class representing the compute plan of a model.
- [`MLModelStructure`](mlmodelstructure-swift.enum.md) — An enum representing the structure of a model.
- [`withMLTensorComputePolicy(_:_:)`](withmltensorcomputepolicy(____)-8stx9~fb87a3.md) — Calls the given closure within a task-local context using the specified compute policy to influence what compute device tensor operations are executed on.
- [`withMLTensorComputePolicy(_:_:)`](withmltensorcomputepolicy(____)-6z33x~c88fbb.md) — Calls the given closure within a task-local context using the specified compute policy to influence what compute device tensor operations are executed on.
