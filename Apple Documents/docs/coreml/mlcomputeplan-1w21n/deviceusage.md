---
title: "MLComputePlan.DeviceUsage"
path: /documentation/coreml/mlcomputeplan-1w21n/deviceusage
url: https://developer.apple.com/documentation/coreml/mlcomputeplan-1w21n/deviceusage
kind: struct
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+"
---

# MLComputePlan.DeviceUsage

*Structure*

The anticipated compute devices that would be used for executing a layer/operation.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+

```swift
struct DeviceUsage
```

## Topics

### Getting the device usage

- [`preferred`](deviceusage/preferred.md) — The compute device that the framework prefers to execute the layer/operation.
- [`supported`](deviceusage/supported.md) — The compute devices that can execute the layer/operation.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the device usage

- [`deviceUsage(for:)`](deviceusage(for_)~b413ee.md) — Returns the anticipated compute devices that would be used for executing a NeuralNetwork layer.
- [`deviceUsage(for:)`](deviceusage(for_)-9em1q~f2709f.md) — Returns the anticipated compute devices that would be used for executing a NeuralNetwork layer.
- [`deviceUsage(for:)`](deviceusage(for_)-7cdlm~10712e.md) — Returns the anticipated compute devices that would be used for executing a MLProgram operation.
