---
title: "DispatchWorkloop"
path: /documentation/dispatch/dispatchworkloop
url: https://developer.apple.com/documentation/dispatch/dispatchworkloop
kind: class
module: Dispatch
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# DispatchWorkloop

*Class*

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
class DispatchWorkloop
```

## Topics

### Structures

- [`DispatchWorkloop.Attributes`](dispatchworkloop/attributes.md)

### Initializers

- [`init(label:attributes:autoreleaseFrequency:osWorkgroup:)`](dispatchworkloop/init(label_attributes_autoreleasefrequency_osworkgroup_)~a8c58f.md)

## Relationships

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Executor`](../swift/executor.md) — A service that can execute jobs.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Scheduler`](../combine/scheduler.md) — A protocol that defines when and how to execute a closure.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SerialExecutor`](../swift/serialexecutor.md) — A service that executes jobs.
- [`TaskExecutor`](../swift/taskexecutor.md) — An executor that may be used as preferred executor by a task.
