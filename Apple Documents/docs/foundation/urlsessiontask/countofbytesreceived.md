---
title: "countOfBytesReceived"
path: /documentation/foundation/urlsessiontask/countofbytesreceived
url: https://developer.apple.com/documentation/foundation/urlsessiontask/countofbytesreceived
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# countOfBytesReceived

*Instance Property*

The number of bytes that the task has received from the server in the response body.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var countOfBytesReceived: Int64 { get }
```

## Discussion

To be notified when this value changes, implement the [`urlSession(_:dataTask:didReceive:)`](../urlsessiondatadelegate/urlsession(__datatask_didreceive_)~465529.md) delegate method (for data and upload tasks) or the [`urlSession(_:downloadTask:didWriteData:totalBytesWritten:totalBytesExpectedToWrite:)`](../urlsessiondownloaddelegate/urlsession(__downloadtask_didwritedata_totalbyteswritten_totalbytesexpectedtowrite_)~185033.md) method (for download tasks).

## See Also

### Obtaining task progress

- [`progress`](progress.md) — A representation of the overall task progress.
- [`countOfBytesExpectedToReceive`](countofbytesexpectedtoreceive.md) — The number of bytes that the task expects to receive in the response body.
- [`countOfBytesExpectedToSend`](countofbytesexpectedtosend.md) — The number of bytes that the task expects to send in the request body.
- [`countOfBytesSent`](countofbytessent.md) — The number of bytes that the task has sent to the server in the request body.
- [`NSURLSessionTransferSizeUnknown`](../nsurlsessiontransfersizeunknown.md) — The total size of the transfer cannot be determined.
