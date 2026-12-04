---
title: "MLComputePlan.Cost"
path: /documentation/coreml/mlcomputeplan-1w21n/cost
url: https://developer.apple.com/documentation/coreml/mlcomputeplan-1w21n/cost
kind: struct
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+"
---

# MLComputePlan.Cost

*Structure*

A struct containing information on the estimated cost of executing a layer/operation.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+

```swift
struct Cost
```

## Topics

### Accessing the weight

- [`weight`](cost/weight.md) — The estimated workload of executing the operation over the total model evaluation. The value is between [0.0, 1.0].

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the estimated cost

- [`estimatedCost(of:)`](estimatedcost(of_)~212128.md) — Returns the estimated cost of executing a MLProgram operation.
