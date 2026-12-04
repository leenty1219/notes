---
title: "BGContinuedProcessingTaskRequest.SubmissionStrategy"
path: /documentation/backgroundtasks/bgcontinuedprocessingtaskrequest/submissionstrategy
url: https://developer.apple.com/documentation/backgroundtasks/bgcontinuedprocessingtaskrequest/submissionstrategy
kind: enum
module: Background Tasks
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# BGContinuedProcessingTaskRequest.SubmissionStrategy

*Enumeration*

The ways your app suggests the system handle your task’s submission under varying conditions.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
enum SubmissionStrategy
```

## Overview

The Continuous Background Task request ([`BGContinuedProcessingTaskRequest`](../bgcontinuedprocessingtaskrequest.md)) property [`strategy`](strategy.md) is of this type.

For more information on submission strategies, see [Performing long-running tasks on iOS and iPadOS](../performing-long-running-tasks-on-ios-and-ipados.md).

## Topics

### Choosing a strategy

- [`BGContinuedProcessingTaskRequest.SubmissionStrategy.fail`](submissionstrategy/fail.md) — An option that fails the submission of a continuous background task if the system can’t run it immediately.
- [`BGContinuedProcessingTaskRequest.SubmissionStrategy.queue`](submissionstrategy/queue.md) — An option that queues a continuous background task to begin as soon as possible.

### Creating a strategy

- [`init(rawValue:)`](submissionstrategy/init(rawvalue_)~856649.md) — Creates a submission strategy.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Choosing a processing strategy

- [`strategy`](strategy.md) — The submission strategy for the scheduler to abide by.
