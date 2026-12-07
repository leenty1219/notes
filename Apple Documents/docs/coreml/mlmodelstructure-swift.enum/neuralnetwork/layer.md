---
title: "MLModelStructure.NeuralNetwork.Layer"
path: /documentation/coreml/mlmodelstructure-swift.enum/neuralnetwork/layer
url: https://developer.apple.com/documentation/coreml/mlmodelstructure-swift.enum/neuralnetwork/layer
kind: struct
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+"
---

# MLModelStructure.NeuralNetwork.Layer

*Structure*

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+

```swift
struct Layer
```

## Topics

### Accessing layer properties

- [`inputNames`](layer/inputnames.md) — The input names.
- [`name`](layer/name.md) — The layer name.
- [`outputNames`](layer/outputnames.md) — The output names.
- [`type`](layer/type.md) — The type of the layer, e,g, “elementwise”, “pooling”, etc.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the layers

- [`layers`](layers.md) — The topologically sorted layers in the NeuralNetwork.
