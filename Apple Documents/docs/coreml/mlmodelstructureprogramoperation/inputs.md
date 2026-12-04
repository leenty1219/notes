---
title: "inputs"
path: /documentation/coreml/mlmodelstructureprogramoperation/inputs
url: https://developer.apple.com/documentation/coreml/mlmodelstructureprogramoperation/inputs
kind: property
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# inputs

*Instance Property*

The arguments to the Operation.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```occ
@property (nonatomic, copy, readonly) NSDictionary<NSString *,MLModelStructureProgramArgument *> * inputs;
```

## See Also

### Accessing the program operation properties

- [`blocks`](blocks.md) — Nested blocks for loops and conditionals, e.g., a conditional block will have two entries here.
- [`operatorName`](operatorname.md) — The name of the operator, e.g., “conv”, “pool”, “softmax”, etc.
- [`outputs`](outputs.md) — The outputs of the Operation.
