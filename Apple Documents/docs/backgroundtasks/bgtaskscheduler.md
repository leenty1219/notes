---
title: "BGTaskScheduler"
path: /documentation/backgroundtasks/bgtaskscheduler
url: https://developer.apple.com/documentation/backgroundtasks/bgtaskscheduler
kind: class
module: Background Tasks
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+"
---

# BGTaskScheduler

*Class*

A class for scheduling tasks that add background support to your app’s most critical work.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+

```swift
class BGTaskScheduler
```

## Mentioned in

- [Performing long-running tasks on iOS and iPadOS](performing-long-running-tasks-on-ios-and-ipados.md)

## Overview

Background tasks give your app a way to run code even when the app is suspended:

- To register, schedule, and run tasks in the background, see [Using background tasks to update your app](../uikit/using-background-tasks-to-update-your-app.md).
- To submit work in the foreground that can finish even if the app moves to the background, see [Performing long-running tasks on iOS and iPadOS](performing-long-running-tasks-on-ios-and-ipados.md).

## Topics

### Getting the shared task scheduler

- [`shared`](bgtaskscheduler/shared.md) — The shared background task scheduler instance.

### Checking task requirements

- [`supportedResources`](bgtaskscheduler/supportedresources.md) — Additional system resources that a continuous background task can request.

### Scheduling a task

- [`register(forTaskWithIdentifier:using:launchHandler:)`](bgtaskscheduler/register(fortaskwithidentifier_using_launchhandler_)~6e677a.md) — Register a launch handler for the task with the associated identifier that’s executed on the specified queue.
- [`submit(_:)`](bgtaskscheduler/submit(__)~f952e5.md) — Submit a previously registered background task for execution. *(deprecated)*

### Canceling a task

- [`cancel(taskRequestWithIdentifier:)`](bgtaskscheduler/cancel(taskrequestwithidentifier_)~912fe9.md) — Cancel a previously scheduled task request.
- [`cancelAllTaskRequests()`](bgtaskscheduler/cancelalltaskrequests().md) — Cancel all scheduled task requests.

### Getting all scheduled tasks

- [`getPendingTaskRequests(completionHandler:)`](bgtaskscheduler/getpendingtaskrequests(completionhandler_)~3195ca.md) — Request a list of unexecuted scheduled task requests.

### Handling errors

- [`BGTaskScheduler.Error`](bgtaskscheduler/error.md) — The Errors for the `BGTaskSchedulerError` domain.
- [`BGTaskScheduler.Error.Code`](bgtaskscheduler/error/code.md) — An enumeration of the task scheduling errors.
- [`errorDomain`](bgtaskscheduler/errordomain.md) — The background tasks error domain as a string.

### Instance Methods

- [`submitTaskRequest(_:completionHandler:)`](bgtaskscheduler/submittaskrequest(__completionhandler_)~80ffd9.md) — Submits a background task request to be scheduled with a completion handler.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Essentials

- [Background Tasks updates](../updates/backgroundtasks.md) — Learn about important changes in Background Tasks.
- [`BGTask`](bgtask.md) — An abstract class for the framework’s tasks.
