---
title: "URLSession.DelayedRequestDisposition"
path: /documentation/foundation/urlsession/delayedrequestdisposition
url: https://developer.apple.com/documentation/foundation/urlsession/delayedrequestdisposition
kind: enum
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# URLSession.DelayedRequestDisposition

*Enumeration*

The action to take on a delayed URL session task.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum DelayedRequestDisposition
```

## Overview

The values of this enumeration indicate how to handle a task with a delayed start time (as set with the [`earliestBeginDate`](../urlsessiontask/earliestbegindate.md) property). When the task is ready to start, it calls the [`urlSession(_:task:willBeginDelayedRequest:completionHandler:)`](../urlsessiontaskdelegate/urlsession(__task_willbegindelayedrequest_completionhandler_)~7bd3ee.md) method of [`URLSessionTaskDelegate`](../urlsessiontaskdelegate.md). The implementation of this method must call the provided completion handler, passing in one case of this enumeration as the first argument. If the [`URLSession.DelayedRequestDisposition.useNewRequest`](delayedrequestdisposition/usenewrequest.md) disposition is used for the first argument, the caller must also provide a new [`NSURLRequest`](../nsurlrequest.md) as the second argument.

## Topics

### Dispositions

- [`URLSession.DelayedRequestDisposition.cancel`](delayedrequestdisposition/cancel.md) — A disposition indicating that the task should be canceled.
- [`URLSession.DelayedRequestDisposition.continueLoading`](delayedrequestdisposition/continueloading.md) — A disposition indicating that the task should proceed with the original request.
- [`URLSession.DelayedRequestDisposition.useNewRequest`](delayedrequestdisposition/usenewrequest.md) — A disposition indicating that the task should use a new request to perform the network load.

### Initializers

- [`init(rawValue:)`](delayedrequestdisposition/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling delayed and waiting tasks

- [`urlSession(_:task:willBeginDelayedRequest:completionHandler:)`](../urlsessiontaskdelegate/urlsession(__task_willbegindelayedrequest_completionhandler_)~7bd3ee.md) — Tells the delegate that a delayed URL session task will now begin loading.
- [`urlSession(_:taskIsWaitingForConnectivity:)`](../urlsessiontaskdelegate/urlsession(__taskiswaitingforconnectivity_)~14e892.md) — Tells the delegate that the task is waiting until suitable connectivity is available before beginning the network load.
