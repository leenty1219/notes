---
title: "MLOptimizationHints"
path: /documentation/coreml/mloptimizationhints-swift.struct
url: https://developer.apple.com/documentation/coreml/mloptimizationhints-swift.struct
kind: struct
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+"
---

# MLOptimizationHints

*Structure*

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+

```swift
struct MLOptimizationHints
```

## Topics

### Creating optimization hints

- [`init()`](mloptimizationhints-swift.struct/init().md) — Construct an MLOptimizationHints

### Getting the reshape frequency

- [`reshapeFrequency`](mloptimizationhints-swift.struct/reshapefrequency-swift.property.md) — The anticipated reshape frequency
- [`MLOptimizationHints.ReshapeFrequency`](mloptimizationhints-swift.struct/reshapefrequency-swift.enum.md) — The anticipated frequency of changing input shapes.

### Getting the specialization strategy

- [`specializationStrategy`](mloptimizationhints-swift.struct/specializationstrategy-swift.property.md) — Optimization strategy for the model specialization.
- [`MLOptimizationHints.SpecializationStrategy`](mloptimizationhints-swift.struct/specializationstrategy-swift.enum.md) — The optimization strategy for the model specialization.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Supporting types

- [`MLModelConfiguration`](mlmodelconfiguration.md) — The settings for creating or updating a machine learning model.
- [`MLKey`](mlkey.md) — An abstract base class for machine learning key types.
