---
title: "maximumMessageSize"
path: /documentation/foundation/urlsessionwebsockettask/maximummessagesize
url: https://developer.apple.com/documentation/foundation/urlsessionwebsockettask/maximummessagesize
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# maximumMessageSize

*Instance Property*

The maximum number of bytes to buffer before the receive call fails with an error.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var maximumMessageSize: Int { get set }
```

## Discussion

This value includes the sum of all bytes from continuation frames. Receive calls will fail once the task reaches this limit.

## See Also

### Sending and receiving data

- [`send(_:completionHandler:)`](send(__completionhandler_)~17f458.md) — Sends a WebSocket message, receiving the result in a completion handler.
- [`URLSessionWebSocketTask.Message`](message.md) — An enumeration of the types of messages sent and received.
- [`receive(completionHandler:)`](receive(completionhandler_)~044964.md) — Reads a WebSocket message once all the frames of the message are available.
