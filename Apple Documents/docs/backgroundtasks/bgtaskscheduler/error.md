---
title: "BGTaskScheduler.Error"
path: /documentation/backgroundtasks/bgtaskscheduler/error
url: https://developer.apple.com/documentation/backgroundtasks/bgtaskscheduler/error
kind: struct
module: Background Tasks
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+"
---

# BGTaskScheduler.Error

*Structure*

The Errors for the `BGTaskSchedulerError` domain.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+

```swift
struct Error
```

## Topics

### Getting the error codes

- [`BGTaskScheduler.Error.Code`](error/code.md) — An enumeration of the task scheduling errors.
- [`notPermitted`](error/notpermitted.md) — A task scheduling error that indicates the app isn’t permitted to launch the task.
- [`tooManyPendingTaskRequests`](error/toomanypendingtaskrequests.md) — A task scheduling error that indicates there are too many pending tasks of the type requested.
- [`unavailable`](error/unavailable.md) — A task scheduling error that indicates the app or extension can’t schedule background work.

### Getting the error domain

- [`errorDomain`](error/errordomain.md) — The background tasks error domain as a string.

### Type Properties

- [`immediateRunIneligible`](error/immediaterunineligible.md)

## Relationships

### Conforms To

- [`CustomNSError`](../../foundation/customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling errors

- [`BGTaskScheduler.Error.Code`](error/code.md) — An enumeration of the task scheduling errors.
- [`errorDomain`](errordomain.md) — The background tasks error domain as a string.
