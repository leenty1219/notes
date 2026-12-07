---
title: "URLSessionTask.State"
path: /documentation/foundation/urlsessiontask/state-swift.enum
url: https://developer.apple.com/documentation/foundation/urlsessiontask/state-swift.enum
kind: enum
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLSessionTask.State

*Enumeration*

Constants for determining the current state of a task.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum State
```

## Topics

### Task states

- [`URLSessionTask.State.running`](state-swift.enum/running.md) — The task is currently being serviced by the session.
- [`URLSessionTask.State.suspended`](state-swift.enum/suspended.md) — The task was suspended by the app.
- [`URLSessionTask.State.canceling`](state-swift.enum/canceling.md) — The task has received a `cancel` message.
- [`URLSessionTask.State.completed`](state-swift.enum/completed.md) — The task has completed (without being canceled), and the task’s delegate receives no further callbacks.

### Initializers

- [`init(rawValue:)`](state-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Controlling the task state

- [`cancel()`](cancel().md) — Cancels the task.
- [`resume()`](resume().md) — Resumes the task, if it is suspended.
- [`suspend()`](suspend().md) — Temporarily suspends a task.
- [`state`](state-swift.property.md) — The current state of the task—active, suspended, in the process of being canceled, or completed.
- [`priority`](priority.md) — The relative priority at which you’d like a host to handle the task, specified as a floating point value between `0.0` (lowest priority) and `1.0` (highest priority).
- [URL session task priority](../url-session-task-priority.md) — Constants for providing task priority hints to a host, used with the [`priority`](priority.md) property.
