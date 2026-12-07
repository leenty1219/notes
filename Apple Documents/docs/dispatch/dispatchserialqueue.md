---
title: "DispatchSerialQueue"
path: /documentation/dispatch/dispatchserialqueue
url: https://developer.apple.com/documentation/dispatch/dispatchserialqueue
kind: class
module: Dispatch
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# DispatchSerialQueue

*Class*

A custom dispatch queue that schedules tasks for serial execution on an arbitrary thread.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
class DispatchSerialQueue
```

## Overview

You do not create objects of this type directly. You receive a queue of the appropriate type when you create a new [`DispatchQueue`](dispatchqueue.md) object.

## Topics

### Structures

- [`DispatchSerialQueue.Attributes`](dispatchserialqueue/attributes.md)

### Initializers

- [`init(label:qos:attributes:autoreleaseFrequency:target:)`](dispatchserialqueue/init(label_qos_attributes_autoreleasefrequency_target_)~9ba672.md)

## Relationships

### Inherited By

- [`OS_dispatch_queue_main`](os_dispatch_queue_main-swift.class.md) — A system-provided dispatch queue that schedules tasks for serial execution on the app’s main thread.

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

## See Also

### Creating a Dispatch Queue

- [`main`](dispatchqueue/main.md) — The dispatch queue associated with the main thread of the current process.
- [`global(qos:)`](dispatchqueue/global(qos_)~1e6648.md) — Returns the global system queue with the specified quality-of-service class.
- [`init(label:qos:attributes:autoreleaseFrequency:target:)`](dispatchqueue/init(label_qos_attributes_autoreleasefrequency_target_)~9ba672.md) — Creates a new dispatch queue to which you can submit blocks.
- [`DispatchQoS.QoSClass`](dispatchqos/qosclass-swift.enum.md) — Quality-of-service classes that specify the priorities for executing tasks.
- [`DispatchQueue.Attributes`](dispatchqueue/attributes.md) — Attributes that define the behavior of a dispatch queue.
- [`DispatchQueue.AutoreleaseFrequency`](dispatchqueue/autoreleasefrequency.md) — Constants indicating the frequency with which a dispatch queue autoreleases objects.
- [`OS_dispatch_queue_main`](os_dispatch_queue_main-swift.class.md) — A system-provided dispatch queue that schedules tasks for serial execution on the app’s main thread.
- [`OS_dispatch_queue_global`](os_dispatch_queue_global-swift.class.md) — A system-provided dispatch queue that schedules tasks for concurrent execution.
- [`DispatchConcurrentQueue`](dispatchconcurrentqueue.md) — A custom dispatch queue that schedules tasks for concurrent execution.
- [`dispatch_queue_main_t`](dispatch_queue_main_t.md) — A dispatch queue that is bound to the app’s main thread and executes tasks serially on that thread.
- [`dispatch_queue_global_t`](dispatch_queue_global_t.md) — A dispatch queue that executes tasks concurrently using threads from the global thread pool.
- [`dispatch_queue_serial_t`](dispatch_queue_serial_t.md) — A dispatch queue that executes tasks serially in first-in, first-out (FIFO) order.
- [`dispatch_queue_concurrent_t`](dispatch_queue_concurrent_t.md) — A dispatch queue that executes tasks concurrently and in any order, respecting any barriers that may be in place.
