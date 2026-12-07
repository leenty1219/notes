---
title: "estimatedCostOfMLProgramOperation:"
path: /documentation/coreml/mlcomputeplan-85vdw/estimatedcostofmlprogramoperation:
url: https://developer.apple.com/documentation/coreml/mlcomputeplan-85vdw/estimatedcostofmlprogramoperation:
kind: method
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# estimatedCostOfMLProgramOperation:

*Instance Method*

Returns the estimated cost of executing an ML Program operation.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```occ
- (MLComputePlanCost *) estimatedCostOfMLProgramOperation:(MLModelStructureProgramOperation *) operation;
```

## Parameters

- `operation`: An ML Program operation.

## Return Value

The estimated cost of executing the operation or nil if the cost couldn’t be estimated.

## See Also

### Getting the estimated cost

- [`MLComputePlanCost`](../mlcomputeplancost.md) — A class that represents the estimated cost of executing a layer or operation.
