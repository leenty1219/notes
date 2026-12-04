---
title: "DispatchGroup"
path: /documentation/dispatch/dispatchgroup
url: https://developer.apple.com/documentation/dispatch/dispatchgroup
kind: class
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchGroup

*Class*

A group of tasks that you monitor as a single unit.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class DispatchGroup
```

## Overview

Groups allow you to aggregate a set of tasks and synchronize behaviors on the group. You attach multiple work items to a group and schedule them for asynchronous execution on the same queue or different queues. When all work items finish executing, the group executes its completion handler. You can also wait synchronously for all tasks in the group to finish executing.

## Topics

### Creating a Dispatch Group

- [`init()`](dispatchgroup/init().md) — Creates a new group to which you can assign block objects.

### Adding a Completion Handler

- [`notify(qos:flags:queue:execute:)`](dispatchgroup/notify(qos_flags_queue_execute_)~4c50cf.md) — Schedules the submission of a block with the specified attributes to a queue when all tasks in the current group have finished executing.
- [`notify(queue:work:)`](dispatchgroup/notify(queue_work_)~4f742a.md) — Schedules the submission of a block to a queue when all tasks in the current group have finished executing.

### Waiting for Tasks to Finish Executing

- [`wait()`](dispatchgroup/wait().md) — Waits synchronously for the previously submitted work to finish.
- [`wait(timeout:)`](dispatchgroup/wait(timeout_)~97af03.md) — Waits synchronously for the previously submitted work to complete, and returns if the work is not completed before the specified timeout period has elapsed.
- [`wait(wallTimeout:)`](dispatchgroup/wait(walltimeout_)~bf10fc.md) — Waits synchronously for the previously submitted work to complete, and returns if the work is not completed before the specified timeout period has elapsed.

### Updating the Group Manually

- [`enter()`](dispatchgroup/enter().md) — Explicitly indicates that a block has entered the group.
- [`leave()`](dispatchgroup/leave().md) — Explicitly indicates that a block in the group finished executing.

## Relationships

### Inherits From

- [`DispatchObject`](dispatchobject.md) — The base class for most dispatch types.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Queues and Tasks

- [`DispatchQueue`](dispatchqueue.md) — An object that manages the execution of tasks serially or concurrently on your app’s main thread or on a background thread.
- [`DispatchWorkItem`](dispatchworkitem.md) — The work you want to perform, encapsulated in a way that lets you attach a completion handle or execution dependencies.
- [Dispatch Queue](dispatch-queue.md) — An object that manages the execution of tasks serially or concurrently on your app’s main thread or on a background thread.
- [Dispatch Work Item](dispatch-work-item.md) — The work you want to perform, encapsulated in a way that lets you attach a completion handle or execution dependencies.
- [Dispatch Group](dispatch-group.md) — A group of tasks that you monitor as a single unit.
- [Workloop](workloop.md) — A dispatch object that prioritizes the execution of tasks based on their quality-of-service (QoS) level.
