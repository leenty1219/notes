---
title: "webSocketTask(with:protocols:)"
path: /documentation/foundation/urlsession/websockettask(with:protocols:)
url: https://developer.apple.com/documentation/foundation/urlsession/websockettask(with:protocols:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# webSocketTask(with:protocols:)

*Instance Method*

Creates a WebSocket task given a URL and an array of protocols.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func webSocketTask(with url: URL, protocols: [String]) -> URLSessionWebSocketTask
```

## Parameters

- `url`: The WebSocket URL with which to connect.
- `protocols`: An array of protocols to negotiate with the server.

## Discussion

During the WebSocket handshake, the task uses the provided protocols to negotiate a preferred protocol with the server.

> **Note**
>
>  The protocol doesn’t affect the WebSocket framing. More details on the protocol are available in [RFC 6455, The WebSocket Protocol](https://tools.ietf.org/html/rfc6455).

## See Also

### Adding WebSocket tasks to a session

- [`webSocketTask(with:)`](websockettask(with_)-87ipz~810cc0.md) — Creates a WebSocket task for the provided URL.
- [`webSocketTask(with:)`](websockettask(with_)-mtks~bcf77e.md) — Creates a WebSocket task for the provided URL request.
- [`URLSessionWebSocketTask`](../urlsessionwebsockettask.md) — A URL session task that communicates over the WebSockets protocol standard.
- [`URLSessionWebSocketDelegate`](../urlsessionwebsocketdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to WebSocket tasks.
