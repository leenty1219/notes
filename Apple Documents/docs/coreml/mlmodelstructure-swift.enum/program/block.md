---
title: "MLModelStructure.Program.Block"
path: /documentation/coreml/mlmodelstructure-swift.enum/program/block
url: https://developer.apple.com/documentation/coreml/mlmodelstructure-swift.enum/program/block
kind: struct
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+"
---

# MLModelStructure.Program.Block

*Structure*

A struct representing a block in the Program.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+

```swift
struct Block
```

## Topics

### Accessing the properties

- [`inputs`](block/inputs.md) — The inputs to the block.
- [`operations`](block/operations.md) — The operations in the block.
- [`outputNames`](block/outputnames.md) — The output names.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the program types

- [`MLModelStructure.Program.Argument`](argument.md) — A struct representing an argument in the Program.
- [`MLModelStructure.Program.Function`](function.md) — A struct representing a function in the Program.
- [`MLModelStructure.Program.NamedValueType`](namedvaluetype.md) — A struct representing a named type in a Program.
- [`MLModelStructure.Program.Operation`](operation.md) — A struct representing an Operation in the Program.
- [`MLModelStructure.Program.Value`](value.md) — A struct representing the value of a variable in the Program.
- [`MLModelStructure.Program.ValueType`](valuetype.md) — A struct representing the type of a variable in the Program.
- [`MLModelStructure.Program.Binding`](binding.md) — An enum representing a binding.
