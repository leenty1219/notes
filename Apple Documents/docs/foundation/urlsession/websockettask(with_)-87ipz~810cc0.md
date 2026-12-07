---
title: "webSocketTask(with:)"
path: /documentation/foundation/urlsession/websockettask(with:)-87ipz
url: https://developer.apple.com/documentation/foundation/urlsession/websockettask(with:)-87ipz
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# webSocketTask(with:)

*Instance Method*

Creates a WebSocket task for the provided URL.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func webSocketTask(with url: URL) -> URLSessionWebSocketTask
```

## Parameters

- `url`: The WebSocket URL with which to connect.

## Discussion

The provided URL must have a `ws` or `wss` scheme.

## See Also

### Adding WebSocket tasks to a session

- [`webSocketTask(with:)`](websockettask(with_)-mtks~bcf77e.md) — Creates a WebSocket task for the provided URL request.
- [`webSocketTask(with:protocols:)`](websockettask(with_protocols_)~a764bd.md) — Creates a WebSocket task given a URL and an array of protocols.
- [`URLSessionWebSocketTask`](../urlsessionwebsockettask.md) — A URL session task that communicates over the WebSockets protocol standard.
- [`URLSessionWebSocketDelegate`](../urlsessionwebsocketdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to WebSocket tasks.
