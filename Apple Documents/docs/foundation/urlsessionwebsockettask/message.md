---
title: "URLSessionWebSocketTask.Message"
path: /documentation/foundation/urlsessionwebsockettask/message
url: https://developer.apple.com/documentation/foundation/urlsessionwebsockettask/message
kind: enum
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# URLSessionWebSocketTask.Message

*Enumeration*

An enumeration of the types of messages sent and received.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum Message
```

## Topics

### Message types

- [`URLSessionWebSocketTask.Message.data(_:)`](message/data(__)~ebca2f.md) — A WebSocket message that contains a block of data.
- [`URLSessionWebSocketTask.Message.string(_:)`](message/string(__)~8c665d.md) — A WebSocket message that contains a string.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Sending and receiving data

- [`send(_:completionHandler:)`](send(__completionhandler_)~17f458.md) — Sends a WebSocket message, receiving the result in a completion handler.
- [`receive(completionHandler:)`](receive(completionhandler_)~044964.md) — Reads a WebSocket message once all the frames of the message are available.
- [`maximumMessageSize`](maximummessagesize.md) — The maximum number of bytes to buffer before the receive call fails with an error.
