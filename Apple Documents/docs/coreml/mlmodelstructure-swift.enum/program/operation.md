---
title: "MLModelStructure.Program.Operation"
path: /documentation/coreml/mlmodelstructure-swift.enum/program/operation
url: https://developer.apple.com/documentation/coreml/mlmodelstructure-swift.enum/program/operation
kind: struct
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+"
---

# MLModelStructure.Program.Operation

*Structure*

A struct representing an Operation in the Program.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+

```swift
struct Operation
```

## Topics

### Accessing the properties

- [`blocks`](operation/blocks.md) — Nested blocks for loops and conditionals, e.g., a conditional block will have two entries here.
- [`inputs`](operation/inputs.md) — The arguments to the Operation.
- [`operatorName`](operation/operatorname.md) — The name of the operator, e.g., “conv”, “pool”, “softmax”, etc.
- [`outputs`](operation/outputs.md) — The outputs of the Operation.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the program types

- [`MLModelStructure.Program.Argument`](argument.md) — A struct representing an argument in the Program.
- [`MLModelStructure.Program.Block`](block.md) — A struct representing a block in the Program.
- [`MLModelStructure.Program.Function`](function.md) — A struct representing a function in the Program.
- [`MLModelStructure.Program.NamedValueType`](namedvaluetype.md) — A struct representing a named type in a Program.
- [`MLModelStructure.Program.Value`](value.md) — A struct representing the value of a variable in the Program.
- [`MLModelStructure.Program.ValueType`](valuetype.md) — A struct representing the type of a variable in the Program.
- [`MLModelStructure.Program.Binding`](binding.md) — An enum representing a binding.
