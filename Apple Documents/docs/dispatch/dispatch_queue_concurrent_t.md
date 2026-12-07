---
title: "dispatch_queue_concurrent_t"
path: /documentation/dispatch/dispatch_queue_concurrent_t
url: https://developer.apple.com/documentation/dispatch/dispatch_queue_concurrent_t
kind: typealias
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# dispatch_queue_concurrent_t

*Type Alias*

A dispatch queue that executes tasks concurrently and in any order, respecting any barriers that may be in place.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias dispatch_queue_concurrent_t = DispatchConcurrentQueue
```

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
- [`DispatchSerialQueue`](dispatchserialqueue.md) — A custom dispatch queue that schedules tasks for serial execution on an arbitrary thread.
- [`DispatchConcurrentQueue`](dispatchconcurrentqueue.md) — A custom dispatch queue that schedules tasks for concurrent execution.
- [`dispatch_queue_main_t`](dispatch_queue_main_t.md) — A dispatch queue that is bound to the app’s main thread and executes tasks serially on that thread.
- [`dispatch_queue_global_t`](dispatch_queue_global_t.md) — A dispatch queue that executes tasks concurrently using threads from the global thread pool.
- [`dispatch_queue_serial_t`](dispatch_queue_serial_t.md) — A dispatch queue that executes tasks serially in first-in, first-out (FIFO) order.
