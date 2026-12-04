---
title: "taskInterval"
path: /documentation/foundation/urlsessiontaskmetrics/taskinterval
url: https://developer.apple.com/documentation/foundation/urlsessiontaskmetrics/taskinterval
kind: property
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# taskInterval

*Instance Property*

The time interval between when a task is instantiated and when the task is completed.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var taskInterval: DateInterval { get }
```

## See Also

### Accessing task metrics

- [`transactionMetrics`](transactionmetrics.md) — An array of metrics for each individual request-response transaction made during the execution of the task.
- [`URLSessionTaskTransactionMetrics`](../urlsessiontasktransactionmetrics.md) — An object that encapsualtes the performance metrics collected by the URL Loading System during the execution of a session task.
- [`redirectCount`](redirectcount.md) — The number of redirects that occurred during the execution of the task.
