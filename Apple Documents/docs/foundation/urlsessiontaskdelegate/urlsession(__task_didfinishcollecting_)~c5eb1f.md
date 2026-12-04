---
title: "urlSession(_:task:didFinishCollecting:)"
path: /documentation/foundation/urlsessiontaskdelegate/urlsession(_:task:didfinishcollecting:)
url: https://developer.apple.com/documentation/foundation/urlsessiontaskdelegate/urlsession(_:task:didfinishcollecting:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# urlSession(_:task:didFinishCollecting:)

*Instance Method*

Tells the delegate that the session finished collecting metrics for the task.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
optional func urlSession(_ session: URLSession, task: URLSessionTask, didFinishCollecting metrics: URLSessionTaskMetrics)
```

## Parameters

- `session`: The session collecting the metrics.
- `task`: The task whose metrics have been collected.
- `metrics`: The collected metrics.

## See Also

### Collecting task metrics

- [`URLSessionTaskMetrics`](../urlsessiontaskmetrics.md) — An object encapsulating the metrics for a session task.
