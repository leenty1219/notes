---
title: "cancel(taskRequestWithIdentifier:)"
path: /documentation/backgroundtasks/bgtaskscheduler/cancel(taskrequestwithidentifier:)
url: https://developer.apple.com/documentation/backgroundtasks/bgtaskscheduler/cancel(taskrequestwithidentifier:)
kind: method
module: Background Tasks
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+"
---

# cancel(taskRequestWithIdentifier:)

*Instance Method*

Cancel a previously scheduled task request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+

```swift
func cancel(taskRequestWithIdentifier identifier: String)
```

## Parameters

- `identifier`: The string identifier of the task request to cancel.

## See Also

### Canceling a task

- [`cancelAllTaskRequests()`](cancelalltaskrequests().md) — Cancel all scheduled task requests.
