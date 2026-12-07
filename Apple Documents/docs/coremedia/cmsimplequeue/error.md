---
title: "CMSimpleQueue.Error"
path: /documentation/coremedia/cmsimplequeue/error
url: https://developer.apple.com/documentation/coremedia/cmsimplequeue/error
kind: struct
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSimpleQueue.Error

*Structure*

A structure that defines errors that queue operations can produce.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Error
```

## Topics

### Errors

- [`allocationFailed`](error/allocationfailed.md) — The system failed to allocate memory.
- [`queueIsFull`](error/queueisfull.md) — An operation failed because the queue is full.
- [`parameterOutOfRange`](error/parameteroutofrange.md) — You passed a parameter to a function that’s outside the range of allowed values.
- [`requiredParameterMissing`](error/requiredparametermissing.md) — You failed to pass a required parameter to a function.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
