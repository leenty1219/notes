---
title: "URLSessionWebSocketDelegate"
path: /documentation/foundation/urlsessionwebsocketdelegate
url: https://developer.apple.com/documentation/foundation/urlsessionwebsocketdelegate
kind: protocol
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# URLSessionWebSocketDelegate

*Protocol*

A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to WebSocket tasks.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol URLSessionWebSocketDelegate : URLSessionTaskDelegate
```

## Topics

### Handling WebSocket lifecycle events

- [`urlSession(_:webSocketTask:didOpenWithProtocol:)`](urlsessionwebsocketdelegate/urlsession(__websockettask_didopenwithprotocol_)~2194ca.md) — Tells the delegate that the WebSocket task successfully negotiated the handshake with the endpoint, indicating the negotiated protocol.
- [`urlSession(_:webSocketTask:didCloseWith:reason:)`](urlsessionwebsocketdelegate/urlsession(__websockettask_didclosewith_reason_)~e1f2a9.md) — Tells the delegate that the WebSocket task received a close frame from the server endpoint, optionally including a close code and reason from the server.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`URLSessionDelegate`](urlsessiondelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle session-level events, like session life cycle changes.
- [`URLSessionTaskDelegate`](urlsessiontaskdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events.

## See Also

### Adding WebSocket tasks to a session

- [`webSocketTask(with:)`](urlsession/websockettask(with_)-87ipz~810cc0.md) — Creates a WebSocket task for the provided URL.
- [`webSocketTask(with:)`](urlsession/websockettask(with_)-mtks~bcf77e.md) — Creates a WebSocket task for the provided URL request.
- [`webSocketTask(with:protocols:)`](urlsession/websockettask(with_protocols_)~a764bd.md) — Creates a WebSocket task given a URL and an array of protocols.
- [`URLSessionWebSocketTask`](urlsessionwebsockettask.md) — A URL session task that communicates over the WebSockets protocol standard.
