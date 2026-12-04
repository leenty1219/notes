---
title: "URLSessionTaskDelegate"
path: /documentation/foundation/urlsessiontaskdelegate
url: https://developer.apple.com/documentation/foundation/urlsessiontaskdelegate
kind: protocol
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLSessionTaskDelegate

*Protocol*

A protocol that defines methods that URL session instances call on their delegates to handle task-level events.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol URLSessionTaskDelegate : URLSessionDelegate
```

## Mentioned in

- [Uploading streams of data](uploading-streams-of-data.md)
- [Downloading files from websites](downloading-files-from-websites.md)
- [Fetching website data into memory](fetching-website-data-into-memory.md)
- [Uploading data to a website](uploading-data-to-a-website.md)

## Overview

You use this protocol in one of two ways, depending on how you use a [`URLSession`](urlsession.md):

- If you create tasks with Swift’s `async`-`await` syntax, using methods like [`bytes(for:delegate:)`](urlsession/bytes(for_delegate_)~539ea9.md) and [`data(for:delegate:)`](urlsession/data(for_delegate_)~5688fa.md), you pass a `delegate` argument of this type. The delegate receives callbacks for things like task progress, while the call point awaits the completion of the task.
- If you add tasks to the session with methods like [`dataTask(with:)`](urlsession/datatask(with_)-10dy7~23d6c9.md) and [`downloadTask(with:)`](urlsession/downloadtask(with_)-1onj~2a5115.md), then you implement this protocol’s methods in a [`delegate`](urlsession/delegate.md) you set on the session. This session delegate may also implement other protocols as appropriate, like [`URLSessionDownloadDelegate`](urlsessiondownloaddelegate.md) and [`URLSessionDataDelegate`](urlsessiondatadelegate.md). You can also assign a delegate of this type directly to the task to intercept callbacks before the task delivers them to the session’s delegate.

> **Note**
>
>  Your [`URLSession`](urlsession.md) object doesn’t need to have a delegate. If you don’t assign a delegate, the session uses a system-provided delegate. In this case, you must provide a completion callback or use the Swift `async`-`await` methods to obtain the data.

## Topics

### Handling task life cycle changes

- [`urlSession(_:task:didCompleteWithError:)`](urlsessiontaskdelegate/urlsession(__task_didcompletewitherror_)~5d4fed.md) — Tells the delegate that the task finished transferring data.

### Handling redirects

- [`urlSession(_:task:willPerformHTTPRedirection:newRequest:completionHandler:)`](urlsessiontaskdelegate/urlsession(__task_willperformhttpredirection_newrequest_completionhandler_)~533c2d.md) — Tells the delegate that the remote server requested an HTTP redirect.

### Working with upload tasks

- [`urlSession(_:task:didSendBodyData:totalBytesSent:totalBytesExpectedToSend:)`](urlsessiontaskdelegate/urlsession(__task_didsendbodydata_totalbytessent_totalbytesexpectedtosend_)~ee6808.md) — Periodically informs the delegate of the progress of sending body content to the server.
- [`urlSession(_:task:needNewBodyStream:)`](urlsessiontaskdelegate/urlsession(__task_neednewbodystream_)~e9a77f.md) — Tells the delegate when a task requires a new request body stream to send to the remote server.

### Handling authentication challenges

- [`urlSession(_:task:didReceive:completionHandler:)`](urlsessiontaskdelegate/urlsession(__task_didreceive_completionhandler_)~864868.md) — Requests credentials from the delegate in response to an authentication request from the remote server.
- [`URLSession.AuthChallengeDisposition`](urlsession/authchallengedisposition.md) — Constants passed by session or task delegates to the provided continuation block in response to an authentication challenge.

### Handling delayed and waiting tasks

- [`urlSession(_:task:willBeginDelayedRequest:completionHandler:)`](urlsessiontaskdelegate/urlsession(__task_willbegindelayedrequest_completionhandler_)~7bd3ee.md) — Tells the delegate that a delayed URL session task will now begin loading.
- [`URLSession.DelayedRequestDisposition`](urlsession/delayedrequestdisposition.md) — The action to take on a delayed URL session task.
- [`urlSession(_:taskIsWaitingForConnectivity:)`](urlsessiontaskdelegate/urlsession(__taskiswaitingforconnectivity_)~14e892.md) — Tells the delegate that the task is waiting until suitable connectivity is available before beginning the network load.

### Collecting task metrics

- [`urlSession(_:task:didFinishCollecting:)`](urlsessiontaskdelegate/urlsession(__task_didfinishcollecting_)~c5eb1f.md) — Tells the delegate that the session finished collecting metrics for the task.
- [`URLSessionTaskMetrics`](urlsessiontaskmetrics.md) — An object encapsulating the metrics for a session task.

### Instance Methods

- [`urlSession(_:didCreateTask:)`](urlsessiontaskdelegate/urlsession(__didcreatetask_)~9ef2e4.md)
- [`urlSession(_:task:didReceiveInformationalResponse:)`](urlsessiontaskdelegate/urlsession(__task_didreceiveinformationalresponse_)~897119.md)
- [`urlSession(_:task:needNewBodyStreamFrom:completionHandler:)`](urlsessiontaskdelegate/urlsession(__task_neednewbodystreamfrom_completionhandler_)~90e232.md) — Tells the delegate if a task requires a new body stream starting from the given offset. This may be necessary when resuming a failed upload task.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`URLSessionDelegate`](urlsessiondelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle session-level events, like session life cycle changes.

### Inherited By

- [`URLSessionDataDelegate`](urlsessiondatadelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to data and upload tasks.
- [`URLSessionDownloadDelegate`](urlsessiondownloaddelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to download tasks.
- [`URLSessionStreamDelegate`](urlsessionstreamdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to stream tasks.
- [`URLSessionWebSocketDelegate`](urlsessionwebsocketdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to WebSocket tasks.

## See Also

### Working with a delegate

- [`delegate`](urlsession/delegate.md) — The delegate assigned when this object was created.
- [`URLSessionDelegate`](urlsessiondelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle session-level events, like session life cycle changes.
- [`delegateQueue`](urlsession/delegatequeue.md) — The operation queue provided when this object was created.
