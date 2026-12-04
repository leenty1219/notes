---
title: "MLCustomLayer"
path: /documentation/coreml/mlcustomlayer
url: https://developer.apple.com/documentation/coreml/mlcustomlayer
kind: protocol
module: Core ML
platforms: "iOS 11.2+, iPadOS 11.2+, Mac Catalyst 13.1+, macOS 10.13.2+, tvOS 11.2+, visionOS 1.0+, watchOS 4.2+"
---

# MLCustomLayer

*Protocol*

An interface that defines the behavior of a custom layer in your neural network model.

**Availability:** iOS 11.2+, iPadOS 11.2+, Mac Catalyst 13.1+, macOS 10.13.2+, tvOS 11.2+, visionOS 1.0+, watchOS 4.2+

```swift
protocol MLCustomLayer
```

## Mentioned in

- [Creating and Integrating a Model with Custom Layers](creating-and-integrating-a-model-with-custom-layers.md)

## Overview

You use the [`MLCustomLayer`](mlcustomlayer.md) protocol to define the behavior of your own neural network layers in Core ML models. You can deploy novel or proprietary models on your own release schedule. Custom layers also provide a mechanism for pre- or post-processing during model evaluation.

## Topics

### Creating a layer

- [`init(parameters:)`](mlcustomlayer/init(parameters_)~474663.md) — Initializes the custom layer implementation.

### Integrating a layer

- [`setWeightData(_:)`](mlcustomlayer/setweightdata(__)~a51a24.md) — Assigns the weights for the connections within the layer.
- [`outputShapes(forInputShapes:)`](mlcustomlayer/outputshapes(forinputshapes_)~66bbc1.md) — Calculates the shapes of the output of this layer for the given input shapes.

### Evaluating a layer

- [`evaluate(inputs:outputs:)`](mlcustomlayer/evaluate(inputs_outputs_)~990420.md) — Evaluates the custom layer with the given inputs.
- [`encode(commandBuffer:inputs:outputs:)`](mlcustomlayer/encode(commandbuffer_inputs_outputs_)~5f16d6.md) — Encodes GPU commands to evaluate the custom layer.

### Initializers

- [`init(parameterDictionary:)`](mlcustomlayer/init(parameterdictionary_)~7ad0b6.md)

## See Also

### Custom model layers

- [Creating and Integrating a Model with Custom Layers](creating-and-integrating-a-model-with-custom-layers.md) — Add models with custom neural-network layers to your app.
