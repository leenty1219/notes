---
title: "outputs"
path: /documentation/coreml/mlmodelstructure-swift.enum/program/operation/outputs
url: https://developer.apple.com/documentation/coreml/mlmodelstructure-swift.enum/program/operation/outputs
kind: property
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+"
---

# outputs

*Instance Property*

The outputs of the Operation.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+

```swift
let outputs: [MLModelStructure.Program.NamedValueType]
```

## See Also

### Accessing the properties

- [`blocks`](blocks.md) — Nested blocks for loops and conditionals, e.g., a conditional block will have two entries here.
- [`inputs`](inputs.md) — The arguments to the Operation.
- [`operatorName`](operatorname.md) — The name of the operator, e.g., “conv”, “pool”, “softmax”, etc.
