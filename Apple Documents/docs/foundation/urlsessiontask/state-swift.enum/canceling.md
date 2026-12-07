---
title: "URLSessionTask.State.canceling"
path: /documentation/foundation/urlsessiontask/state-swift.enum/canceling
url: https://developer.apple.com/documentation/foundation/urlsessiontask/state-swift.enum/canceling
kind: case
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLSessionTask.State.canceling

*Case*

The task has received a `cancel` message.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case canceling
```

## Discussion

The delegate may or may not have received a [`urlSession(_:task:didCompleteWithError:)`](../../urlsessiontaskdelegate/urlsession(__task_didcompletewitherror_)~5d4fed.md) message yet. A task in this state is not subject to timeouts.

## See Also

### Task states

- [`URLSessionTask.State.running`](running.md) — The task is currently being serviced by the session.
- [`URLSessionTask.State.suspended`](suspended.md) — The task was suspended by the app.
- [`URLSessionTask.State.completed`](completed.md) — The task has completed (without being canceled), and the task’s delegate receives no further callbacks.
