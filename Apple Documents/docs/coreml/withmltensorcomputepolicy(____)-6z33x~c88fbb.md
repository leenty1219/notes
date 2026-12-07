---
title: "withMLTensorComputePolicy(_:_:)"
path: /documentation/coreml/withmltensorcomputepolicy(_:_:)-6z33x
url: https://developer.apple.com/documentation/coreml/withmltensorcomputepolicy(_:_:)-6z33x
kind: func
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# withMLTensorComputePolicy(_:_:)

*Function*

Calls the given closure within a task-local context using the specified compute policy to influence what compute device tensor operations are executed on.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func withMLTensorComputePolicy<Result>(_ computePolicy: MLComputePolicy, _ body: () throws -> Result) rethrows -> Result
```

## Parameters

- `computePolicy`: A compute policy that will be set before the closure gets called and restored after the closure returns.
- `body`: A nullary closure. If the closure has a return value, that value is also used as the return value of the `withMLTensorComputePolicy(_:_:)` function.

## Return Value

The return value, if any, of the `body` closure.

## See Also

### Compute plan

- [`MLComputePlan`](mlcomputeplan-1w21n.md) — A class representing the compute plan of a model.
- [`MLModelStructure`](mlmodelstructure-swift.enum.md) — An enum representing the structure of a model.
- [`MLComputePolicy`](mlcomputepolicy.md) — The compute policy determining what compute device, or compute devices, to execute ML workloads on.
- [`withMLTensorComputePolicy(_:_:)`](withmltensorcomputepolicy(____)-8stx9~fb87a3.md) — Calls the given closure within a task-local context using the specified compute policy to influence what compute device tensor operations are executed on.
