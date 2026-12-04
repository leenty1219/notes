---
title: "webSocketTask(with:)"
path: /documentation/foundation/urlsession/websockettask(with:)-mtks
url: https://developer.apple.com/documentation/foundation/urlsession/websockettask(with:)-mtks
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# webSocketTask(with:)

*Instance Method*

Creates a WebSocket task for the provided URL request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func webSocketTask(with request: URLRequest) -> URLSessionWebSocketTask
```

## Parameters

- `request`: A URL request that indicates a WebSockets endpoint with which to connect.

## Discussion

You can modify the request’s properties prior to calling [`resume()`](../urlsessiontask/resume().md) on the task. The task uses these properties during the HTTP handshake phase.

To add custom protocols, add a header with the key `Sec-WebSocket-Protocol`, and a comma-separated list of protocols you want to negotiate with the server. The custom HTTP headers provided by the client remain unchanged for the handshake with the server.

## See Also

### Adding WebSocket tasks to a session

- [`webSocketTask(with:)`](websockettask(with_)-87ipz~810cc0.md) — Creates a WebSocket task for the provided URL.
- [`webSocketTask(with:protocols:)`](websockettask(with_protocols_)~a764bd.md) — Creates a WebSocket task given a URL and an array of protocols.
- [`URLSessionWebSocketTask`](../urlsessionwebsockettask.md) — A URL session task that communicates over the WebSockets protocol standard.
- [`URLSessionWebSocketDelegate`](../urlsessionwebsocketdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to WebSocket tasks.
