---
title: "urlSession(_:webSocketTask:didCloseWith:reason:)"
path: /documentation/foundation/urlsessionwebsocketdelegate/urlsession(_:websockettask:didclosewith:reason:)
url: https://developer.apple.com/documentation/foundation/urlsessionwebsocketdelegate/urlsession(_:websockettask:didclosewith:reason:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# urlSession(_:webSocketTask:didCloseWith:reason:)

*Instance Method*

Tells the delegate that the WebSocket task received a close frame from the server endpoint, optionally including a close code and reason from the server.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
optional func urlSession(_ session: URLSession, webSocketTask: URLSessionWebSocketTask, didCloseWith closeCode: URLSessionWebSocketTask.CloseCode, reason: Data?)
```

## Parameters

- `session`: The session of the WebSocket task that closed.
- `webSocketTask`: The WebSocket task that closed.
- `closeCode`: The close code provided by the server. If the close frame didn’t include a close code, this value is `nil`.
- `reason`: The close reason provided by the server. If the close frame didn’t include a reason, this value is `nil`.

## See Also

### Handling WebSocket lifecycle events

- [`urlSession(_:webSocketTask:didOpenWithProtocol:)`](urlsession(__websockettask_didopenwithprotocol_)~2194ca.md) — Tells the delegate that the WebSocket task successfully negotiated the handshake with the endpoint, indicating the negotiated protocol.
