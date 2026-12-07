---
title: "BGTaskScheduler.Error.Code"
path: /documentation/backgroundtasks/bgtaskscheduler/error/code
url: https://developer.apple.com/documentation/backgroundtasks/bgtaskscheduler/error/code
kind: enum
module: Background Tasks
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+"
---

# BGTaskScheduler.Error.Code

*Enumeration*

An enumeration of the task scheduling errors.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+

```swift
enum Code
```

## Topics

### Identifying an error

- [`BGTaskScheduler.Error.Code.notPermitted`](code/notpermitted.md) — A task scheduling error that indicates the app isn’t permitted to launch the task.
- [`BGTaskScheduler.Error.Code.tooManyPendingTaskRequests`](code/toomanypendingtaskrequests.md) — A task scheduling error that indicates there are too many pending tasks of the type requested.
- [`BGTaskScheduler.Error.Code.unavailable`](code/unavailable.md) — A task scheduling error that indicates the app or extension can’t schedule background work.
- [`BGTaskScheduler.Error.Code.immediateRunIneligible`](code/immediaterunineligible.md) — A task scheduling error that indicates a task request didn’t run immediately due to system conditions.

### Initializers

- [`init(rawValue:)`](code/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling errors

- [`BGTaskScheduler.Error`](../error.md) — The Errors for the `BGTaskSchedulerError` domain.
- [`errorDomain`](../errordomain.md) — The background tasks error domain as a string.
