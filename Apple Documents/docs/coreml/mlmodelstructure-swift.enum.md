---
title: "MLModelStructure"
path: /documentation/coreml/mlmodelstructure-swift.enum
url: https://developer.apple.com/documentation/coreml/mlmodelstructure-swift.enum
kind: enum
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+"
---

# MLModelStructure

*Enumeration*

An enum representing the structure of a model.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+

```swift
enum MLModelStructure
```

## Overview

```
// Load the model structure.
let modelStructure = await try MLModelStructure.load(contentsOf: modelURL)
switch modelStructure {
case .program(let program):
   // Examine ML Program model.
case .neuralNetwork(let neuralNetwork):
   // Examine Neural network model
case .pipeline(let pipeline)
   // Examine Pipeline model
default:
   // The model type is something else.
}
```

## Topics

### Model structures

- [`MLModelStructure.neuralNetwork(_:)`](mlmodelstructure-swift.enum/neuralnetwork(__)~e22e0b.md) — Represents a NeuralNetwork model, the associated value is the structure of the NeuralNetwork.
- [`MLModelStructure.NeuralNetwork`](mlmodelstructure-swift.enum/neuralnetwork.md) — A struct representing the structure of a NeuralNetwork model..
- [`MLModelStructure.pipeline(_:)`](mlmodelstructure-swift.enum/pipeline(__)~b4011b.md) — Represents a Pipeline model, the associated value is the structure of the Pipeline.
- [`MLModelStructure.Pipeline`](mlmodelstructure-swift.enum/pipeline.md) — A struct representing the structure of a Pipeline model..
- [`MLModelStructure.program(_:)`](mlmodelstructure-swift.enum/program(__)~3a00c2.md) — Represents a MLProgram model. the associated value is the structure of the Program.
- [`MLModelStructure.Program`](mlmodelstructure-swift.enum/program.md) — A struct representing the structure of an ML Program model.
- [`MLModelStructure.unsupported`](mlmodelstructure-swift.enum/unsupported.md) — Represents an unsupported model.

### Loading a model structure

- [`load(asset:)`](mlmodelstructure-swift.enum/load(asset_)~448e8f.md) — Load the model structure asynchronously from the model asset.
- [`load(contentsOf:)`](mlmodelstructure-swift.enum/load(contentsof_)~cce902.md) — Load the model structure asynchronously given the location of its on-disk representation.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Compute plan

- [`MLComputePlan`](mlcomputeplan-1w21n.md) — A class representing the compute plan of a model.
- [`MLComputePolicy`](mlcomputepolicy.md) — The compute policy determining what compute device, or compute devices, to execute ML workloads on.
- [`withMLTensorComputePolicy(_:_:)`](withmltensorcomputepolicy(____)-8stx9~fb87a3.md) — Calls the given closure within a task-local context using the specified compute policy to influence what compute device tensor operations are executed on.
- [`withMLTensorComputePolicy(_:_:)`](withmltensorcomputepolicy(____)-6z33x~c88fbb.md) — Calls the given closure within a task-local context using the specified compute policy to influence what compute device tensor operations are executed on.
