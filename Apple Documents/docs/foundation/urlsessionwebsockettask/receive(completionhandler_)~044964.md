---
title: "receive(completionHandler:)"
path: /documentation/foundation/urlsessionwebsockettask/receive(completionhandler:)
url: https://developer.apple.com/documentation/foundation/urlsessionwebsockettask/receive(completionhandler:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# receive(completionHandler:)

*Instance Method*

Reads a WebSocket message once all the frames of the message are available.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@preconcurrency func receive(completionHandler: @escaping @Sendable (Result<URLSessionWebSocketTask.Message, any Error>) -> Void)
```

## Parameters

- `completionHandler`: A closure that receives two parameters: the WebSocket message, and an [`NSError`](../nserror.md) that indicates an error encountered while receiving the message. The error is `nil` if no error occurred.

## Discussion

If the task reaches the [`maximumMessageSize`](maximummessagesize.md) while buffering the frames, this call fails with an error.

## See Also

### Sending and receiving data

- [`send(_:completionHandler:)`](send(__completionhandler_)~17f458.md) — Sends a WebSocket message, receiving the result in a completion handler.
- [`URLSessionWebSocketTask.Message`](message.md) — An enumeration of the types of messages sent and received.
- [`maximumMessageSize`](maximummessagesize.md) — The maximum number of bytes to buffer before the receive call fails with an error.
