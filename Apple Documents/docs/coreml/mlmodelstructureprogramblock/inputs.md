---
title: "inputs"
path: /documentation/coreml/mlmodelstructureprogramblock/inputs
url: https://developer.apple.com/documentation/coreml/mlmodelstructureprogramblock/inputs
kind: property
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# inputs

*Instance Property*

The named inputs to the block.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```occ
@property (nonatomic, copy, readonly) NSArray<MLModelStructureProgramNamedValueType *> * inputs;
```

## See Also

### Accessing the program block properties

- [`operations`](operations.md) — The list of topologically sorted operations in the block.
- [`outputNames`](outputnames.md) — The output names.
