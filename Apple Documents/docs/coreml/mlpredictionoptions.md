---
title: "MLPredictionOptions"
path: /documentation/coreml/mlpredictionoptions
url: https://developer.apple.com/documentation/coreml/mlpredictionoptions
kind: class
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# MLPredictionOptions

*Class*

The options available when making a prediction.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class MLPredictionOptions
```

## Topics

### Getting features

- [`outputBackings`](mlpredictionoptions/outputbackings.md) — A dictionary of feature names and client-allocated buffers.

### Restricting computation to the CPU

- [`usesCPUOnly`](mlpredictionoptions/usescpuonly.md) — A Boolean value that indicates whether a prediction is computed using only the CPU. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Making predictions

- [`prediction(from:)`](mlmodel/prediction(from_)~1c45d3.md)
- [`prediction(from:options:)`](mlmodel/prediction(from_options_)~ac495e.md)
- [`predictions(fromBatch:)`](mlmodel/predictions(frombatch_)~dcfcc9.md) — Generates predictions for each input feature provider within the batch provider.
- [`predictions(from:options:)`](mlmodel/predictions(from_options_)~f69c6d.md) — Generates a prediction for each input feature provider within the batch provider using the prediction options.
- [`prediction(from:using:)`](mlmodel/prediction(from_using_)~28d85d.md)
- [`prediction(from:using:options:)`](mlmodel/prediction(from_using_options_)~eb1e13.md)
- [`Background Inference`](../bundleresources/entitlements/com.apple.developer.background-tasks.continued-processing.inference.md) — An entitlement that lets a background task run inference on the Neural Engine.
