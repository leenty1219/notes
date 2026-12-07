---
title: "MLOptimizationHints"
path: /documentation/coreml/mloptimizationhints-c.class
url: https://developer.apple.com/documentation/coreml/mloptimizationhints-c.class
kind: class
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# MLOptimizationHints

*Class*

MLOptimizationHints

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```occ
@interface MLOptimizationHints : NSObject
```

## Overview

An object to hold hints that CoreML could use for further optimization

## Topics

### Getting the reshape frequency

- [`reshapeFrequency`](mloptimizationhints-c.class/reshapefrequency.md) — The anticipated reshape frequency

### Getting the specialization strategy

- [`specializationStrategy`](mloptimizationhints-c.class/specializationstrategy.md) — Optimization strategy for the model specialization.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Optimization

- [Analyzing a Core ML model’s performance in Xcode](analyzing-a-core-ml-model-s-performance-in-xcode.md) — Measure how your model runs on your Mac or a connected device by generating a performance report in Xcode.
