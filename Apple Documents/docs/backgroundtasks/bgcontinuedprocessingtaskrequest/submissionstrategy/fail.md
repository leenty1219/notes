---
title: "BGContinuedProcessingTaskRequest.SubmissionStrategy.fail"
path: /documentation/backgroundtasks/bgcontinuedprocessingtaskrequest/submissionstrategy/fail
url: https://developer.apple.com/documentation/backgroundtasks/bgcontinuedprocessingtaskrequest/submissionstrategy/fail
kind: case
module: Background Tasks
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# BGContinuedProcessingTaskRequest.SubmissionStrategy.fail

*Case*

An option that fails the submission of a continuous background task if the system can’t run it immediately.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
case fail
```

## Mentioned in

- [Performing long-running tasks on iOS and iPadOS](../../performing-long-running-tasks-on-ios-and-ipados.md)

## Discussion

Task processing might not start right away if the system is currently resource constrainted.

## See Also

### Choosing a strategy

- [`BGContinuedProcessingTaskRequest.SubmissionStrategy.queue`](queue.md) — An option that queues a continuous background task to begin as soon as possible.
