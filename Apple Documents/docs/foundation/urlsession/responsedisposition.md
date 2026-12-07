---
title: "URLSession.ResponseDisposition"
path: /documentation/foundation/urlsession/responsedisposition
url: https://developer.apple.com/documentation/foundation/urlsession/responsedisposition
kind: enum
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLSession.ResponseDisposition

*Enumeration*

Constants indicating how a data or upload session should proceed after receiving the initial headers.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum ResponseDisposition
```

## Overview

When a data or upload task first receives a response, it calls the  [`urlSession(_:dataTask:didReceive:completionHandler:)`](../urlsessiondatadelegate/urlsession(__datatask_didreceive_completionhandler_)~56d4ca.md) method of [`URLSessionDataDelegate`](../urlsessiondatadelegate.md). Implement this method to inspect the received [`URLResponse`](../urlresponse.md) and then call the provided completion handler. The first parameter to the completion handler is of this type, a disposition that tells the task how to proceed.

## Topics

### Task dispositions

- [`URLSession.ResponseDisposition.cancel`](responsedisposition/cancel.md) — Cancel the load.
- [`URLSession.ResponseDisposition.allow`](responsedisposition/allow.md) — Allow the load operation to continue.
- [`URLSession.ResponseDisposition.becomeDownload`](responsedisposition/becomedownload.md) — Convert the response for this request to use a [`URLSessionDownloadTask`](../urlsessiondownloadtask.md).
- [`URLSession.ResponseDisposition.becomeStream`](responsedisposition/becomestream.md) — Convert the response for this request to use a [`URLSessionStreamTask`](../urlsessionstreamtask.md).

### Initializers

- [`init(rawValue:)`](responsedisposition/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling task life cycle changes

- [`urlSession(_:dataTask:didReceive:completionHandler:)`](../urlsessiondatadelegate/urlsession(__datatask_didreceive_completionhandler_)~56d4ca.md) — Tells the delegate that the data task received the initial reply (headers) from the server.
- [`urlSession(_:dataTask:didBecome:)`](../urlsessiondatadelegate/urlsession(__datatask_didbecome_)-60op5~d0e856.md) — Tells the delegate that the data task was changed to a download task.
- [`urlSession(_:dataTask:didBecome:)`](../urlsessiondatadelegate/urlsession(__datatask_didbecome_)-7nqzu~811a9d.md) — Tells the delegate that the data task was changed to a stream task.
