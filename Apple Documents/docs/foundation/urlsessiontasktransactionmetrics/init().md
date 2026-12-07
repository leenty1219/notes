---
title: "init()"
path: /documentation/foundation/urlsessiontasktransactionmetrics/init()
url: https://developer.apple.com/documentation/foundation/urlsessiontasktransactionmetrics/init()
kind: init
module: Foundation
platforms: "iOS 10.0+ (deprecated 13.0), iPadOS 10.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.15), tvOS 10.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 6.0)"
---

# init()

*Initializer*

Creates a transaction metrics instance.

**Availability:** iOS 10.0+ (deprecated 13.0), iPadOS 10.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.15), tvOS 10.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 6.0)

```swift
init()
```

## Discussion

You should never need to create your own [`URLSessionTaskTransactionMetrics`](../urlsessiontasktransactionmetrics.md) instances. The [`URLSession`](../urlsession.md) creates task transaction metrics as part of the [`URLSessionTaskMetrics`](../urlsessiontaskmetrics.md) instance that it delivers to the [`urlSession(_:task:didFinishCollecting:)`](../urlsessiontaskdelegate/urlsession(__task_didfinishcollecting_)~c5eb1f.md) method of [`URLSessionTaskDelegate`](../urlsessiontaskdelegate.md).

## See Also

### Creating transaction metrics

- [`new()`](new().md) — Creates a new transaction metrics instance. *(deprecated)*
