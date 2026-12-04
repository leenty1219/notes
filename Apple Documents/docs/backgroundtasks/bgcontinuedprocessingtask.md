---
title: "BGContinuedProcessingTask"
path: /documentation/backgroundtasks/bgcontinuedprocessingtask
url: https://developer.apple.com/documentation/backgroundtasks/bgcontinuedprocessingtask
kind: class
module: Background Tasks
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# BGContinuedProcessingTask

*Class*

A task that starts in the foreground and can continue running in the background as needed.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
class BGContinuedProcessingTask
```

## Mentioned in

- [Performing long-running tasks on iOS and iPadOS](performing-long-running-tasks-on-ios-and-ipados.md)

## Overview

This task works with [`BGContinuedProcessingTaskRequest`](bgcontinuedprocessingtaskrequest.md).

The system displays the progress of this task in a Live Activity and a person can cancel it through the interface if they wish.

The system can terminate a continuous background task abruptly depending on run-time conditions, for example, under resource constraints. Your implementation needs to report progress using the [`ProgressReporting`](../foundation/progressreporting.md) protocol that this task conforms to. The system prioritizes the termination of tasks that reflect minimal or no progress, when resources become constrained.

For more information on Continuous Background Task requests, see [Performing long-running tasks on iOS and iPadOS](performing-long-running-tasks-on-ios-and-ipados.md).

## Topics

### Titling the task

- [`title`](bgcontinuedprocessingtask/title.md) — The localized title displayed to a person.
- [`subtitle`](bgcontinuedprocessingtask/subtitle.md) — The localized subtitle displayed to a person.
- [`updateTitle(_:subtitle:)`](bgcontinuedprocessingtask/updatetitle(__subtitle_)~b7d4d6.md) — Update the task title and subtitle that the system displays to a person.

## Relationships

### Inherits From

- [`BGTask`](bgtask.md) — An abstract class for the framework’s tasks.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`ProgressReporting`](../foundation/progressreporting.md) — An interface for objects that report progress using a single progress instance.

## See Also

### Foreground tasks with background support

- [Performing long-running tasks on iOS and iPadOS](performing-long-running-tasks-on-ios-and-ipados.md) — Use a continuous background task to do work that can complete as needed.
- [`Background GPU Access`](../bundleresources/entitlements/com.apple.developer.background-tasks.continued-processing.gpu.md) — The entitlement the system requires for a continuous background task to use the GPU.
