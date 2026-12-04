---
title: "MLModelStructure.NeuralNetwork"
path: /documentation/coreml/mlmodelstructure-swift.enum/neuralnetwork
url: https://developer.apple.com/documentation/coreml/mlmodelstructure-swift.enum/neuralnetwork
kind: struct
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+"
---

# MLModelStructure.NeuralNetwork

*Structure*

A struct representing the structure of a NeuralNetwork model..

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+

```swift
struct NeuralNetwork
```

## Topics

### Accessing the layers

- [`layers`](neuralnetwork/layers.md) — The topologically sorted layers in the NeuralNetwork.
- [`MLModelStructure.NeuralNetwork.Layer`](neuralnetwork/layer.md)

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Model structures

- [`MLModelStructure.neuralNetwork(_:)`](neuralnetwork(__)~e22e0b.md) — Represents a NeuralNetwork model, the associated value is the structure of the NeuralNetwork.
- [`MLModelStructure.pipeline(_:)`](pipeline(__)~b4011b.md) — Represents a Pipeline model, the associated value is the structure of the Pipeline.
- [`MLModelStructure.Pipeline`](pipeline.md) — A struct representing the structure of a Pipeline model..
- [`MLModelStructure.program(_:)`](program(__)~3a00c2.md) — Represents a MLProgram model. the associated value is the structure of the Program.
- [`MLModelStructure.Program`](program.md) — A struct representing the structure of an ML Program model.
- [`MLModelStructure.unsupported`](unsupported.md) — Represents an unsupported model.
