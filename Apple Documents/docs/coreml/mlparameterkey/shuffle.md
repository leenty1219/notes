---
title: "shuffle"
path: /documentation/coreml/mlparameterkey/shuffle
url: https://developer.apple.com/documentation/coreml/mlparameterkey/shuffle
kind: property
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# shuffle

*Type Property*

The key you use to access the shuffle parameter, a Boolean value that determines whether the model randomizes the data between epochs.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
class var shuffle: MLParameterKey { get }
```

## Discussion

The value type for the [`shuffle`](shuffle.md) key is an [`Bool`](../../swift/bool.md).

## See Also

### Accessing model update parameters

- [`learningRate`](learningrate.md) — The key you use to access the optimizer’s learning rate parameter.
- [`momentum`](momentum.md) — The key you use to access the stochastic gradient descent (SGD) optimizer’s momentum parameter.
- [`miniBatchSize`](minibatchsize.md) — The key you use to access the optimizer’s mini batch-size parameter.
- [`beta1`](beta1.md) — The key you use to access the Adam optimizer’s first beta parameter.
- [`beta2`](beta2.md) — The key you use to access the Adam optimizer’s second beta parameter.
- [`eps`](eps.md) — The key you use to access the Adam optimizer’s epsilon parameter.
- [`epochs`](epochs.md) — The key you use to access the optimizer’s epochs parameter.
- [`seed`](seed.md) — The key you use to access the seed parameter that initializes the random number generator for the shuffle option.
