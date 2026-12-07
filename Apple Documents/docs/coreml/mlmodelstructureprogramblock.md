---
title: "MLModelStructureProgramBlock"
path: /documentation/coreml/mlmodelstructureprogramblock
url: https://developer.apple.com/documentation/coreml/mlmodelstructureprogramblock
kind: class
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# MLModelStructureProgramBlock

*Class*

A class representing a block in the Program.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```occ
@interface MLModelStructureProgramBlock : NSObject
```

## Topics

### Accessing the program block properties

- [`inputs`](mlmodelstructureprogramblock/inputs.md) — The named inputs to the block.
- [`operations`](mlmodelstructureprogramblock/operations.md) — The list of topologically sorted operations in the block.
- [`outputNames`](mlmodelstructureprogramblock/outputnames.md) — The output names.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

## See Also

### Model structure

- [`MLModelStructure`](mlmodelstructure-c.class.md) — A class representing the structure of a model.
- [`MLModelStructureNeuralNetwork`](mlmodelstructureneuralnetwork.md) — A class representing the structure of a NeuralNetwork model.
- [`MLModelStructureNeuralNetworkLayer`](mlmodelstructureneuralnetworklayer.md) — A class representing a layer in a NeuralNetwork.
- [`MLModelStructurePipeline`](mlmodelstructurepipeline.md) — A class representing the structure of a Pipeline model.
- [`MLModelStructureProgram`](mlmodelstructureprogram.md) — A class representing the structure of an ML Program model.
- [`MLModelStructureProgramArgument`](mlmodelstructureprogramargument.md) — A class representing an argument in the Program.
- [`MLModelStructureProgramBinding`](mlmodelstructureprogrambinding.md) — A class representing a binding in the Program
- [`MLModelStructureProgramFunction`](mlmodelstructureprogramfunction.md) — A class representing a function in the Program.
- [`MLModelStructureProgramNamedValueType`](mlmodelstructureprogramnamedvaluetype.md) — A class representing a named value type in a Program.
- [`MLModelStructureProgramOperation`](mlmodelstructureprogramoperation.md) — A class representing an Operation in a Program.
- [`MLModelStructureProgramValue`](mlmodelstructureprogramvalue.md) — A class representing a constant value in the Program.
- [`MLModelStructureProgramValueType`](mlmodelstructureprogramvaluetype.md) — A class representing the type of a value or a variable in the Program.
