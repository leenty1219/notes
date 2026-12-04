---
title: "operations"
path: /documentation/coreml/mlmodelstructureprogramblock/operations
url: https://developer.apple.com/documentation/coreml/mlmodelstructureprogramblock/operations
kind: property
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# operations

*Instance Property*

The list of topologically sorted operations in the block.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```occ
@property (nonatomic, copy, readonly) NSArray<MLModelStructureProgramOperation *> * operations;
```

## See Also

### Accessing the program block properties

- [`inputs`](inputs.md) — The named inputs to the block.
- [`outputNames`](outputnames.md) — The output names.
