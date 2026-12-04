---
title: "operatorName"
path: /documentation/coreml/mlmodelstructureprogramoperation/operatorname
url: https://developer.apple.com/documentation/coreml/mlmodelstructureprogramoperation/operatorname
kind: property
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# operatorName

*Instance Property*

The name of the operator, e.g., “conv”, “pool”, “softmax”, etc.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```occ
@property (nonatomic, copy, readonly) NSString * operatorName;
```

## See Also

### Accessing the program operation properties

- [`blocks`](blocks.md) — Nested blocks for loops and conditionals, e.g., a conditional block will have two entries here.
- [`inputs`](inputs.md) — The arguments to the Operation.
- [`outputs`](outputs.md) — The outputs of the Operation.
