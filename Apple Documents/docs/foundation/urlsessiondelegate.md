---
title: "URLSessionDelegate"
path: /documentation/foundation/urlsessiondelegate
url: https://developer.apple.com/documentation/foundation/urlsessiondelegate
kind: protocol
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLSessionDelegate

*Protocol*

A protocol that defines methods that URL session instances call on their delegates to handle session-level events, like session life cycle changes.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol URLSessionDelegate : NSObjectProtocol, Sendable
```

## Mentioned in

- [Fetching website data into memory](fetching-website-data-into-memory.md)
- [Performing manual server trust authentication](performing-manual-server-trust-authentication.md)
- [Downloading files in the background](downloading-files-in-the-background.md)
- [Uploading data to a website](uploading-data-to-a-website.md)

## Overview

In addition to the methods defined in this protocol, most delegates should also implement some or all of the methods in the [`URLSessionTaskDelegate`](urlsessiontaskdelegate.md), [`URLSessionDataDelegate`](urlsessiondatadelegate.md), and [`URLSessionDownloadDelegate`](urlsessiondownloaddelegate.md) protocols to handle task-level events. These include events like the beginning and end of individual tasks, and periodic progress updates from data or download tasks.

> **Note**
>
>  Your [`URLSession`](urlsession.md) object doesn’t need to have a delegate. If no delegate is assigned, a system-provided delegate is used, and you must provide a completion callback to obtain the data.

## Topics

### Handling session life cycle changes

- [`urlSession(_:didBecomeInvalidWithError:)`](urlsessiondelegate/urlsession(__didbecomeinvalidwitherror_)~e1201f.md) — Tells the URL session that the session has been invalidated.
- [`urlSessionDidFinishEvents(forBackgroundURLSession:)`](urlsessiondelegate/urlsessiondidfinishevents(forbackgroundurlsession_)~381478.md) — Tells the delegate that all messages enqueued for a session have been delivered.

### Handling authentication challenges

- [`urlSession(_:didReceive:completionHandler:)`](urlsessiondelegate/urlsession(__didreceive_completionhandler_)~12a0b4.md) — Requests credentials from the delegate in response to a session-level authentication request from the remote server.
- [`URLSession.AuthChallengeDisposition`](urlsession/authchallengedisposition.md) — Constants passed by session or task delegates to the provided continuation block in response to an authentication challenge.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`URLSessionDataDelegate`](urlsessiondatadelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to data and upload tasks.
- [`URLSessionDownloadDelegate`](urlsessiondownloaddelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to download tasks.
- [`URLSessionStreamDelegate`](urlsessionstreamdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to stream tasks.
- [`URLSessionTaskDelegate`](urlsessiontaskdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events.
- [`URLSessionWebSocketDelegate`](urlsessionwebsocketdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to WebSocket tasks.

## See Also

### Working with a delegate

- [`delegate`](urlsession/delegate.md) — The delegate assigned when this object was created.
- [`URLSessionTaskDelegate`](urlsessiontaskdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events.
- [`delegateQueue`](urlsession/delegatequeue.md) — The operation queue provided when this object was created.
