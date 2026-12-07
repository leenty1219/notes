---
title: "urlSession(_:dataTask:didBecome:)"
path: /documentation/foundation/urlsessiondatadelegate/urlsession(_:datatask:didbecome:)-60op5
url: https://developer.apple.com/documentation/foundation/urlsessiondatadelegate/urlsession(_:datatask:didbecome:)-60op5
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urlSession(_:dataTask:didBecome:)

*Instance Method*

Tells the delegate that the data task was changed to a download task.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func urlSession(_ session: URLSession, dataTask: URLSessionDataTask, didBecome downloadTask: URLSessionDownloadTask)
```

## Parameters

- `session`: The session containing the task that was replaced by a download task.
- `dataTask`: The data task that was replaced by a download task.
- `downloadTask`: The new download task that replaced the data task.

## Discussion

When your [`urlSession(_:dataTask:didReceive:completionHandler:)`](urlsession(__datatask_didreceive_completionhandler_)~56d4ca.md) delegate method uses the [`URLSession.ResponseDisposition.becomeDownload`](../urlsession/responsedisposition/becomedownload.md) disposition to convert the request to use a download, the session calls this delegate method to provide you with the new download task. After this call, the session delegate receives no further delegate method calls related to the original data task.

## See Also

### Handling task life cycle changes

- [`urlSession(_:dataTask:didReceive:completionHandler:)`](urlsession(__datatask_didreceive_completionhandler_)~56d4ca.md) — Tells the delegate that the data task received the initial reply (headers) from the server.
- [`URLSession.ResponseDisposition`](../urlsession/responsedisposition.md) — Constants indicating how a data or upload session should proceed after receiving the initial headers.
- [`urlSession(_:dataTask:didBecome:)`](urlsession(__datatask_didbecome_)-7nqzu~811a9d.md) — Tells the delegate that the data task was changed to a stream task.
