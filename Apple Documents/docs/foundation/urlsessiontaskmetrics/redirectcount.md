---
title: "redirectCount"
path: /documentation/foundation/urlsessiontaskmetrics/redirectcount
url: https://developer.apple.com/documentation/foundation/urlsessiontaskmetrics/redirectcount
kind: property
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# redirectCount

*Instance Property*

The number of redirects that occurred during the execution of the task.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var redirectCount: Int { get }
```

## See Also

### Accessing task metrics

- [`transactionMetrics`](transactionmetrics.md) — An array of metrics for each individual request-response transaction made during the execution of the task.
- [`URLSessionTaskTransactionMetrics`](../urlsessiontasktransactionmetrics.md) — An object that encapsualtes the performance metrics collected by the URL Loading System during the execution of a session task.
- [`taskInterval`](taskinterval.md) — The time interval between when a task is instantiated and when the task is completed.
