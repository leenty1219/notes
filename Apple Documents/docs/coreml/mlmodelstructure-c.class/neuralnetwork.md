---
title: "neuralNetwork"
path: /documentation/coreml/mlmodelstructure-c.class/neuralnetwork
url: https://developer.apple.com/documentation/coreml/mlmodelstructure-c.class/neuralnetwork
kind: property
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# neuralNetwork

*Instance Property*

If the model is of NeuralNetwork type then it is the structure of the NeuralNetwork otherwise `nil`.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```occ
@property (nonatomic, strong, readonly, nullable) MLModelStructureNeuralNetwork * neuralNetwork;
```

## See Also

### Model structures

- [`pipeline`](pipeline.md) — If the model is of Pipeline type then it is the structure of the Pipeline otherwise `nil`.
- [`program`](program.md) — If the model is of ML Program type then it is the structure of the ML Program otherwise `nil`.
