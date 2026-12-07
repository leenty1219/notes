---
title: "URLSessionDataDelegate"
path: /documentation/foundation/urlsessiondatadelegate
url: https://developer.apple.com/documentation/foundation/urlsessiondatadelegate
kind: protocol
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLSessionDataDelegate

*Protocol*

A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to data and upload tasks.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol URLSessionDataDelegate : URLSessionTaskDelegate
```

## Mentioned in

- [Fetching website data into memory](fetching-website-data-into-memory.md)
- [Accessing cached data](accessing-cached-data.md)

## Overview

Your session delegate should also implement the methods in the [`URLSessionTaskDelegate`](urlsessiontaskdelegate.md) protocol to handle task-level events that are common to all task types, and methods in the [`URLSessionDelegate`](urlsessiondelegate.md) protocol to handle session-level events.

> **Note**
>
>  A [`URLSession`](urlsession.md) object need not have a delegate. If no delegate is assigned, when you create tasks in that session, you must provide a completion handler block to obtain the data.
>
> Completion handler blocks are primarily intended as an alternative to using a custom delegate. If you create a task using a method that takes a completion handler block, the delegate methods for response and data delivery are not called.

## Topics

### Handling task life cycle changes

- [`urlSession(_:dataTask:didReceive:completionHandler:)`](urlsessiondatadelegate/urlsession(__datatask_didreceive_completionhandler_)~56d4ca.md) — Tells the delegate that the data task received the initial reply (headers) from the server.
- [`URLSession.ResponseDisposition`](urlsession/responsedisposition.md) — Constants indicating how a data or upload session should proceed after receiving the initial headers.
- [`urlSession(_:dataTask:didBecome:)`](urlsessiondatadelegate/urlsession(__datatask_didbecome_)-60op5~d0e856.md) — Tells the delegate that the data task was changed to a download task.
- [`urlSession(_:dataTask:didBecome:)`](urlsessiondatadelegate/urlsession(__datatask_didbecome_)-7nqzu~811a9d.md) — Tells the delegate that the data task was changed to a stream task.

### Receiving data

- [`urlSession(_:dataTask:didReceive:)`](urlsessiondatadelegate/urlsession(__datatask_didreceive_)~465529.md) — Tells the delegate that the data task has received some of the expected data.

### Handling caching

- [`urlSession(_:dataTask:willCacheResponse:completionHandler:)`](urlsessiondatadelegate/urlsession(__datatask_willcacheresponse_completionhandler_)~ca65e4.md) — Asks the delegate whether the data (or upload) task should store the response in the cache.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`URLSessionDelegate`](urlsessiondelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle session-level events, like session life cycle changes.
- [`URLSessionTaskDelegate`](urlsessiontaskdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events.

## See Also

### Adding data tasks to a session

- [`dataTask(with:)`](urlsession/datatask(with_)-10dy7~23d6c9.md) — Creates a task that retrieves the contents of the specified URL.
- [`dataTask(with:completionHandler:)`](urlsession/datatask(with_completionhandler_)-52wk8~1102c4.md) — Creates a task that retrieves the contents of the specified URL, then calls a handler upon completion.
- [`dataTask(with:)`](urlsession/datatask(with_)-7jpys~da8fef.md) — Creates a task that retrieves the contents of a URL based on the specified URL request object.
- [`dataTask(with:completionHandler:)`](urlsession/datatask(with_completionhandler_)-e6xv~31e855.md) — Creates a task that retrieves the contents of a URL based on the specified URL request object, and calls a handler upon completion.
- [`URLSessionDataTask`](urlsessiondatatask.md) — A URL session task that returns downloaded data directly to the app in memory.
