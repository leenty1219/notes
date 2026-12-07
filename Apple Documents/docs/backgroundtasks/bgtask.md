---
title: "BGTask"
path: /documentation/backgroundtasks/bgtask
url: https://developer.apple.com/documentation/backgroundtasks/bgtask
kind: class
module: Background Tasks
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+"
---

# BGTask

*Class*

An abstract class for the framework’s tasks.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+

```swift
class BGTask
```

## Mentioned in

- [Performing long-running tasks on iOS and iPadOS](performing-long-running-tasks-on-ios-and-ipados.md)

## Overview

With the exception of [`BGContinuedProcessingTask`](bgcontinuedprocessingtask.md), which your app executes in the foreground, the system executes [`BGTask`](bgtask.md) subclasses on behalf of your app, while your app is in the background.

## Topics

### Reading Task Information

- [`identifier`](bgtask/identifier.md) — The string identifier of the task.

### Configuring a Task

- [`expirationHandler`](bgtask/expirationhandler.md) — A handler called shortly before the task’s background time expires.
- [`setTaskCompleted(success:)`](bgtask/settaskcompleted(success_)~ea8aa2.md) — Informs the background task scheduler that the task is complete.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`BGAppRefreshTask`](bgapprefreshtask.md) — An object representing a short task typically used to refresh content that’s run while the app is in the background.
- [`BGContinuedProcessingTask`](bgcontinuedprocessingtask.md) — A task that starts in the foreground and can continue running in the background as needed.
- [`BGProcessingTask`](bgprocessingtask.md) — A time-consuming processing task that runs while the app is in the background.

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
- [`BGTaskScheduler`](bgtaskscheduler.md) — A class for scheduling tasks that add background support to your app’s most critical work.
