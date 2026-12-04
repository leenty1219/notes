---
title: "BGContinuedProcessingTaskRequest"
path: /documentation/backgroundtasks/bgcontinuedprocessingtaskrequest
url: https://developer.apple.com/documentation/backgroundtasks/bgcontinuedprocessingtaskrequest
kind: class
module: Background Tasks
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# BGContinuedProcessingTaskRequest

*Class*

A request for a workload that the system continues processing even if a person backgrounds the app.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
class BGContinuedProcessingTaskRequest
```

## Mentioned in

- [Performing long-running tasks on iOS and iPadOS](performing-long-running-tasks-on-ios-and-ipados.md)

## Overview

The app submits this request from the foreground. Submission needs to occur as a result of a person’s action, such as tapping a button. The framework begins processing the task immediately, if possible, and the system allows it to continue running even if the app moves to the background.

For more information on Continuous Background Task requests, see [Performing long-running tasks on iOS and iPadOS](performing-long-running-tasks-on-ios-and-ipados.md).

## Topics

### Creating a task request

- [`init(identifier:title:subtitle:)`](bgcontinuedprocessingtaskrequest/init(identifier_title_subtitle_)~a6290c.md) — Creates an instance on behalf of the currently foregrounded app.

### Identifying resource dependencies

- [`requiredResources`](bgcontinuedprocessingtaskrequest/requiredresources.md) — An option that indicates any special system resources that the task requires.
- [`BGContinuedProcessingTaskRequest.Resources`](bgcontinuedprocessingtaskrequest/resources.md) — Options that specify additional system resources a background task needs.

### Choosing a processing strategy

- [`strategy`](bgcontinuedprocessingtaskrequest/strategy.md) — The submission strategy for the scheduler to abide by.
- [`BGContinuedProcessingTaskRequest.SubmissionStrategy`](bgcontinuedprocessingtaskrequest/submissionstrategy.md) — The ways your app suggests the system handle your task’s submission under varying conditions.

### Titling the task

- [`subtitle`](bgcontinuedprocessingtaskrequest/subtitle.md) — The localized subtitle displayed to a person.
- [`title`](bgcontinuedprocessingtaskrequest/title.md) — The localized task title displayed to a person.

## Relationships

### Inherits From

- [`BGTaskRequest`](bgtaskrequest.md) — An abstract class for representing task requests.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Task requests

- [`BGProcessingTaskRequest`](bgprocessingtaskrequest.md) — A request to launch your app in the background to execute a processing task that can take minutes to complete.
- [`BGAppRefreshTaskRequest`](bgapprefreshtaskrequest.md) — A request to launch your app in the background to execute a short refresh task.
- [`BGTaskRequest`](bgtaskrequest.md) — An abstract class for representing task requests.
- [`BGHealthResearchTaskRequest`](bghealthresearchtaskrequest.md) — A request to launch your app in the background to execute processing for a health research study in which a user participates.
