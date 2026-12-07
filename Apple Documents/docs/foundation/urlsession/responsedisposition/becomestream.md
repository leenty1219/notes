---
title: "URLSession.ResponseDisposition.becomeStream"
path: /documentation/foundation/urlsession/responsedisposition/becomestream
url: https://developer.apple.com/documentation/foundation/urlsession/responsedisposition/becomestream
kind: case
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLSession.ResponseDisposition.becomeStream

*Case*

Convert the response for this request to use a [`URLSessionStreamTask`](../../urlsessionstreamtask.md).

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case becomeStream
```

## Discussion

When used with the completion handler from [`urlSession(_:dataTask:didReceive:completionHandler:)`](../../urlsessiondatadelegate/urlsession(__datatask_didreceive_completionhandler_)~56d4ca.md), this disposition converts the task to a stream task. This will result in your delegate’s [`urlSession(_:dataTask:didBecome:)`](../../urlsessiondatadelegate/urlsession(__datatask_didbecome_)-7nqzu~811a9d.md) being called to provide you with the new stream task that supersedes the current task.

## See Also

### Task dispositions

- [`URLSession.ResponseDisposition.cancel`](cancel.md) — Cancel the load.
- [`URLSession.ResponseDisposition.allow`](allow.md) — Allow the load operation to continue.
- [`URLSession.ResponseDisposition.becomeDownload`](becomedownload.md) — Convert the response for this request to use a [`URLSessionDownloadTask`](../../urlsessiondownloadtask.md).
