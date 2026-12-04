---
title: "urlSession(_:taskIsWaitingForConnectivity:)"
path: /documentation/foundation/urlsessiontaskdelegate/urlsession(_:taskiswaitingforconnectivity:)
url: https://developer.apple.com/documentation/foundation/urlsessiontaskdelegate/urlsession(_:taskiswaitingforconnectivity:)
kind: method
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# urlSession(_:taskIsWaitingForConnectivity:)

*Instance Method*

Tells the delegate that the task is waiting until suitable connectivity is available before beginning the network load.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
optional func urlSession(_ session: URLSession, taskIsWaitingForConnectivity task: URLSessionTask)
```

## Parameters

- `session`: The session that contains the waiting task.
- `task`: The task that is waiting for a change in connectivity.

## Discussion

This method is called if the  [`waitsForConnectivity`](../urlsessionconfiguration/waitsforconnectivity.md) property of [`URLSessionConfiguration`](../urlsessionconfiguration.md) is `true`, and sufficient connectivity is unavailable. The delegate can use this opportunity to update the user interface; for example, by presenting an offline mode or a cellular-only mode.

This method is called, at most, once per task, and only if connectivity is initially unavailable. It is never called for background sessions because `waitsForConnectivity` is ignored for those sessions.

## See Also

### Handling delayed and waiting tasks

- [`urlSession(_:task:willBeginDelayedRequest:completionHandler:)`](urlsession(__task_willbegindelayedrequest_completionhandler_)~7bd3ee.md) — Tells the delegate that a delayed URL session task will now begin loading.
- [`URLSession.DelayedRequestDisposition`](../urlsession/delayedrequestdisposition.md) — The action to take on a delayed URL session task.
