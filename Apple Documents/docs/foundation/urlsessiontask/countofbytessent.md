---
title: "countOfBytesSent"
path: /documentation/foundation/urlsessiontask/countofbytessent
url: https://developer.apple.com/documentation/foundation/urlsessiontask/countofbytessent
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# countOfBytesSent

*Instance Property*

The number of bytes that the task has sent to the server in the request body.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var countOfBytesSent: Int64 { get }
```

## Discussion

This byte count includes *only* the length of the request body itself, not the request headers.

To be notified when this value changes, implement the [`urlSession(_:task:didSendBodyData:totalBytesSent:totalBytesExpectedToSend:)`](../urlsessiontaskdelegate/urlsession(__task_didsendbodydata_totalbytessent_totalbytesexpectedtosend_)~ee6808.md) delegate method.

## See Also

### Obtaining task progress

- [`progress`](progress.md) — A representation of the overall task progress.
- [`countOfBytesExpectedToReceive`](countofbytesexpectedtoreceive.md) — The number of bytes that the task expects to receive in the response body.
- [`countOfBytesReceived`](countofbytesreceived.md) — The number of bytes that the task has received from the server in the response body.
- [`countOfBytesExpectedToSend`](countofbytesexpectedtosend.md) — The number of bytes that the task expects to send in the request body.
- [`NSURLSessionTransferSizeUnknown`](../nsurlsessiontransfersizeunknown.md) — The total size of the transfer cannot be determined.
