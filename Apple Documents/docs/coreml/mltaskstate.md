---
title: "MLTaskState"
path: /documentation/coreml/mltaskstate
url: https://developer.apple.com/documentation/coreml/mltaskstate
kind: enum
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# MLTaskState

*Enumeration*

The state of a machine learning task.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum MLTaskState
```

## Topics

### Transient states

- [`MLTaskState.running`](mltaskstate/running.md) — The state of a machine learning task that’s executing.
- [`MLTaskState.suspended`](mltaskstate/suspended.md) — The state of a machine learning task that’s paused.
- [`MLTaskState.cancelling`](mltaskstate/cancelling.md) — The state of a machine learning task that’s in mid-termination, before it could finish successfully.

### Final states

- [`MLTaskState.completed`](mltaskstate/completed.md) — The state of a machine learning task that has finished successfully.
- [`MLTaskState.failed`](mltaskstate/failed.md) — The state of a machine learning task that has terminated due to an error.

### Creating a task state

- [`init(rawValue:)`](mltaskstate/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Checking the state of a task

- [`state`](mltask/state.md) — The current state of the machine learning task.
- [`error`](mltask/error.md) — The underlying error if the task is in a failed state.
