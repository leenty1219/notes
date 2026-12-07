---
title: "progress"
path: /documentation/foundation/urlsessiontask/progress
url: https://developer.apple.com/documentation/foundation/urlsessiontask/progress
kind: property
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# progress

*Instance Property*

A representation of the overall task progress.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var progress: Progress { get }
```

## Mentioned in

- [Downloading files from websites](../downloading-files-from-websites.md)

## See Also

### Obtaining task progress

- [`countOfBytesExpectedToReceive`](countofbytesexpectedtoreceive.md) — The number of bytes that the task expects to receive in the response body.
- [`countOfBytesReceived`](countofbytesreceived.md) — The number of bytes that the task has received from the server in the response body.
- [`countOfBytesExpectedToSend`](countofbytesexpectedtosend.md) — The number of bytes that the task expects to send in the request body.
- [`countOfBytesSent`](countofbytessent.md) — The number of bytes that the task has sent to the server in the request body.
- [`NSURLSessionTransferSizeUnknown`](../nsurlsessiontransfersizeunknown.md) — The total size of the transfer cannot be determined.
