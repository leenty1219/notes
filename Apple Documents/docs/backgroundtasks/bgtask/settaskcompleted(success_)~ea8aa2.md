---
title: "setTaskCompleted(success:)"
path: /documentation/backgroundtasks/bgtask/settaskcompleted(success:)
url: https://developer.apple.com/documentation/backgroundtasks/bgtask/settaskcompleted(success:)
kind: method
module: Background Tasks
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+"
---

# setTaskCompleted(success:)

*Instance Method*

Informs the background task scheduler that the task is complete.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+

```swift
func setTaskCompleted(success: Bool)
```

## Parameters

- `success`: A `Boolean` indicating if the task completed successfully or not.

## Mentioned in

- [Choosing Background Strategies for Your App](../choosing-background-strategies-for-your-app.md)

## Discussion

Not calling [`setTaskCompleted(success:)`](settaskcompleted(success_)~ea8aa2.md) before the time for the task expires may result in the system killing your app.

You can reschedule an unsuccessful required task.

> **Important**
>
> If you don’t set an expiration handler, the system will mark your task as complete and unsuccessful instead of sending a warning.

## See Also

### Configuring a Task

- [`expirationHandler`](expirationhandler.md) — A handler called shortly before the task’s background time expires.
