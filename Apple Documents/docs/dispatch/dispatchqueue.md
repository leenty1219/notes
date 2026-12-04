---
title: "DispatchQueue"
path: /documentation/dispatch/dispatchqueue
url: https://developer.apple.com/documentation/dispatch/dispatchqueue
kind: class
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchQueue

*Class*

An object that manages the execution of tasks serially or concurrently on your app’s main thread or on a background thread.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class DispatchQueue
```

## Overview

Dispatch queues are FIFO queues to which your application can submit tasks in the form of block objects. Dispatch queues execute tasks either serially or concurrently. Work submitted to dispatch queues executes on a pool of threads managed by the system. Except for the dispatch queue representing your app’s main thread, the system makes no guarantees about which thread it uses to execute a task.

You schedule work items synchronously or asynchronously. When you schedule a work item synchronously, your code waits until that item finishes execution. When you schedule a work item asynchronously, your code continues executing while the work item runs elsewhere.

> **Important**
>
>  Attempting to synchronously execute a work item on the main queue results in deadlock.

### Avoiding Excessive Thread Creation

When designing tasks for concurrent execution, do not call methods that block the current thread of execution. When a task scheduled by a concurrent dispatch queue blocks a thread, the system creates additional threads to run other queued concurrent tasks. If too many tasks block, the system may run out of threads for your app.

Another way that apps consume too many threads is by creating too many private concurrent dispatch queues. Because each dispatch queue consumes thread resources, creating additional concurrent dispatch queues exacerbates the thread consumption problem. Instead of creating private concurrent queues, submit tasks to one of the global concurrent dispatch queues. For serial tasks, set the target of your serial queue to one of the global concurrent queues. That way, you can maintain the serialized behavior of the queue while minimizing the number of separate queues creating threads.

## Topics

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
- [`dispatch_queue_concurrent_t`](dispatch_queue_concurrent_t.md) — A dispatch queue that executes tasks concurrently and in any order, respecting any barriers that may be in place.

### Executing Tasks Asynchronously

- [`async(execute:)`](dispatchqueue/async(execute_)~6a415f.md) — Schedules a work item for immediate execution, and returns immediately.
- [`asyncAfter(deadline:execute:)`](dispatchqueue/asyncafter(deadline_execute_)~8f098d.md) — Schedules a work item for execution at the specified time, and returns immediately.
- [`asyncAfter(deadline:qos:flags:execute:)`](dispatchqueue/asyncafter(deadline_qos_flags_execute_)~019300.md) — Schedules a block for execution using the specified attributes, and returns immediately.
- [`asyncAfter(wallDeadline:execute:)`](dispatchqueue/asyncafter(walldeadline_execute_)~b850a4.md) — Schedules a work item for execution after the specified time, and returns immediately.
- [`asyncAfter(wallDeadline:qos:flags:execute:)`](dispatchqueue/asyncafter(walldeadline_qos_flags_execute_)~81c4d3.md) — Schedules a block for execution using the specified attributes, and returns immediately.

### Executing Tasks Synchronously

- [`sync(execute:)`](dispatchqueue/sync(execute_)-2fzvo~f0bed3.md) — Submits a work item for execution on the current queue and returns after that block finishes executing.
- [`sync(execute:)`](dispatchqueue/sync(execute_)-3segw~82807e.md) — Submits a block object for execution and returns after that block finishes executing.
- [`sync(execute:)`](dispatchqueue/sync(execute_)-20xby~9ce21a.md) — Submits a work item for execution and returns the results from that item after it finishes executing.
- [`sync(flags:execute:)`](dispatchqueue/sync(flags_execute_)~c5cf99.md) — Submits a work item for execution using the specified attributes and returns the results from that item after it finishes executing.
- [`asyncAndWait(execute:)`](dispatchqueue/asyncandwait(execute_)-1udeu~cd998e.md) — Submits a work item for execution and returns only after it finishes executing.

### Executing a Task in Parallel

- [`concurrentPerform(iterations:execute:)`](dispatchqueue/concurrentperform(iterations_execute_)~3de0d9.md) — Submits a single block to the dispatch queue and causes the block to be executed the specified number of times.

### Dispatching Work to Groups

- [`async(group:execute:)`](dispatchqueue/async(group_execute_)~1f872c.md) — Schedules a work item asynchronously for execution and associates it with the specified dispatch group.
- [`async(group:qos:flags:execute:)`](dispatchqueue/async(group_qos_flags_execute_)~ca269b.md) — Schedules a block asynchronously for execution and optionally associates it with a dispatch group.

### Managing Queue Attributes

- [`label`](dispatchqueue/label.md) — The label you assigned to the dispatch queue at creation time.
- [`qos`](dispatchqueue/qos.md) — The quality-of-service level assgined to the queue.
- [`setTarget(queue:)`](dispatchobject/settarget(queue_)~e15891.md) — Specifies the dispatch queue on which to perform work associated with the current object.

### Getting and Setting Contextual Data

- [`setSpecific(key:value:)`](dispatchqueue/setspecific(key_value_)~68fe2d.md) — Sets the key/value data for the specified dispatch queue.
- [`getSpecific(key:)`](dispatchqueue/getspecific(key_)-swift.method~6cc3fa.md) — Returns the value for the key associated with this dispatch queue.
- [`getSpecific(key:)`](dispatchqueue/getspecific(key_)-swift.type.method~f658b2.md) — Returns the value for the key associated with the current execution context.
- [`DispatchSpecificKey`](dispatchspecifickey.md) — A key associated with a specific contextual value on a dispatch queue.

### Managing the Main Dispatch Queue

- [`dispatchMain()`](dispatchmain().md) — Executes blocks submitted to the main queue.

### Scheduling Combine Publishers

- [`DispatchQueue.SchedulerTimeType`](dispatchqueue/schedulertimetype.md) — The scheduler time type used by the dispatch queue.
- [`DispatchQueue.SchedulerOptions`](dispatchqueue/scheduleroptions.md) — A set of options that affect the operation of the dispatch queue scheduler.

### Deprecated

- [`global(priority:)`](dispatchqueue/global(priority_)~b78c74.md)
- [`DispatchQueue.GlobalQueuePriority`](dispatchqueue/globalqueuepriority.md) — Legacy constants for queue priorities.

### Instance Methods

- [`asyncAfterUnsafe(deadline:qos:flags:execute:)`](dispatchqueue/asyncafterunsafe(deadline_qos_flags_execute_)~9e8c2f.md)
- [`asyncAfterUnsafe(wallDeadline:qos:flags:execute:)`](dispatchqueue/asyncafterunsafe(walldeadline_qos_flags_execute_)~7d4e9d.md)
- [`asyncAndWait(execute:)`](dispatchqueue/asyncandwait(execute_)-52p9n~780a40.md)
- [`asyncAndWait(execute:)`](dispatchqueue/asyncandwait(execute_)-pfxy~b164c9.md)
- [`asyncAndWait(flags:execute:)`](dispatchqueue/asyncandwait(flags_execute_)~fc2d4f.md)
- [`asyncUnsafe(group:qos:flags:execute:)`](dispatchqueue/asyncunsafe(group_qos_flags_execute_)~1c5a24.md)

### Default Implementations

- [Scheduler Implementations](dispatchqueue/scheduler-implementations.md)

## Relationships

### Inherits From

- [`DispatchObject`](dispatchobject.md) — The base class for most dispatch types.

### Inherited By

- [`DispatchConcurrentQueue`](dispatchconcurrentqueue.md) — A custom dispatch queue that schedules tasks for concurrent execution.
- [`OS_dispatch_queue_global`](os_dispatch_queue_global-swift.class.md) — A system-provided dispatch queue that schedules tasks for concurrent execution.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Executor`](../swift/executor.md) — A service that can execute jobs.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Scheduler`](../combine/scheduler.md) — A protocol that defines when and how to execute a closure.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TaskExecutor`](../swift/taskexecutor.md) — An executor that may be used as preferred executor by a task.

## See Also

### Queues and Tasks

- [`DispatchWorkItem`](dispatchworkitem.md) — The work you want to perform, encapsulated in a way that lets you attach a completion handle or execution dependencies.
- [`DispatchGroup`](dispatchgroup.md) — A group of tasks that you monitor as a single unit.
- [Dispatch Queue](dispatch-queue.md) — An object that manages the execution of tasks serially or concurrently on your app’s main thread or on a background thread.
- [Dispatch Work Item](dispatch-work-item.md) — The work you want to perform, encapsulated in a way that lets you attach a completion handle or execution dependencies.
- [Dispatch Group](dispatch-group.md) — A group of tasks that you monitor as a single unit.
- [Workloop](workloop.md) — A dispatch object that prioritizes the execution of tasks based on their quality-of-service (QoS) level.
