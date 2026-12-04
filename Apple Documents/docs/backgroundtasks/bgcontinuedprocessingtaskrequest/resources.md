---
title: "BGContinuedProcessingTaskRequest.Resources"
path: /documentation/backgroundtasks/bgcontinuedprocessingtaskrequest/resources
url: https://developer.apple.com/documentation/backgroundtasks/bgcontinuedprocessingtaskrequest/resources
kind: struct
module: Background Tasks
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# BGContinuedProcessingTaskRequest.Resources

*Structure*

Options that specify additional system resources a background task needs.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
struct Resources
```

## Overview

The following properties are of this type:

- Continuous Background Task request ([`BGContinuedProcessingTaskRequest`](../bgcontinuedprocessingtaskrequest.md)) property [`requiredResources`](requiredresources.md).
- [`BGTaskScheduler`](../bgtaskscheduler.md) property [`supportedResources`](../bgtaskscheduler/supportedresources.md).

## Topics

### Identiying a resource

- [`gpu`](resources/gpu.md) — An option that indicates a long-running task requires the GPU.

### Creating a resource

- [`init(rawValue:)`](resources/init(rawvalue_)~856649.md) — Initializes a required resource for a Continuous Background Task by raw value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Identifying resource dependencies

- [`requiredResources`](requiredresources.md) — An option that indicates any special system resources that the task requires.
