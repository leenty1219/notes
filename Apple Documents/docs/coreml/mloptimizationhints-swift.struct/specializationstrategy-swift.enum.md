---
title: "MLOptimizationHints.SpecializationStrategy"
path: /documentation/coreml/mloptimizationhints-swift.struct/specializationstrategy-swift.enum
url: https://developer.apple.com/documentation/coreml/mloptimizationhints-swift.struct/specializationstrategy-swift.enum
kind: enum
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# MLOptimizationHints.SpecializationStrategy

*Enumeration*

The optimization strategy for the model specialization.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
enum SpecializationStrategy
```

## Topics

### Specialization strategies

- [`MLOptimizationHints.SpecializationStrategy.default`](specializationstrategy-swift.enum/default.md) — The strategy that should work well for most applications.
- [`MLOptimizationHints.SpecializationStrategy.fastPrediction`](specializationstrategy-swift.enum/fastprediction.md) — Prefer the prediction latency at the potential cost of specialization time, memory footprint, and the disk space usage of specialized artifacts.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the specialization strategy

- [`specializationStrategy`](specializationstrategy-swift.property.md) — Optimization strategy for the model specialization.
