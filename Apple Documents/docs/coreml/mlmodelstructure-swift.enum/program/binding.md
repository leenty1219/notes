---
title: "MLModelStructure.Program.Binding"
path: /documentation/coreml/mlmodelstructure-swift.enum/program/binding
url: https://developer.apple.com/documentation/coreml/mlmodelstructure-swift.enum/program/binding
kind: enum
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+"
---

# MLModelStructure.Program.Binding

*Enumeration*

An enum representing a binding.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+

```swift
enum Binding
```

## Overview

A Binding  is either a previously defined name of a variable or a constant value in the Program.

## Topics

### Bindings

- [`MLModelStructure.Program.Binding.name(_:)`](binding/name(__)~e498a0.md) — The name of the previously defined variable in the Program.
- [`MLModelStructure.Program.Binding.value(_:)`](binding/value(__)~5603f1.md) — A constant value in the Program.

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
- [`MLModelStructure.Program.Operation`](operation.md) — A struct representing an Operation in the Program.
- [`MLModelStructure.Program.Value`](value.md) — A struct representing the value of a variable in the Program.
- [`MLModelStructure.Program.ValueType`](valuetype.md) — A struct representing the type of a variable in the Program.
