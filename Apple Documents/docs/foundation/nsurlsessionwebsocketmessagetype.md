---
title: "NSURLSessionWebSocketMessageType"
path: /documentation/foundation/nsurlsessionwebsocketmessagetype
url: https://developer.apple.com/documentation/foundation/nsurlsessionwebsocketmessagetype
kind: enum
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# NSURLSessionWebSocketMessageType

*Enumeration*

An enumeration of the types of messages sent and received.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```occ
enum NSURLSessionWebSocketMessageType : NSInteger;
```

## Topics

### Enumeration Cases

- [`NSURLSessionWebSocketMessageTypeData`](nsurlsessionwebsocketmessagetype/nsurlsessionwebsocketmessagetypedata.md)
- [`NSURLSessionWebSocketMessageTypeString`](nsurlsessionwebsocketmessagetype/nsurlsessionwebsocketmessagetypestring.md)

## See Also

### Adding WebSocket tasks to a session

- [`webSocketTask(with:)`](urlsession/websockettask(with_)-87ipz~810cc0.md) — Creates a WebSocket task for the provided URL.
- [`webSocketTask(with:)`](urlsession/websockettask(with_)-mtks~bcf77e.md) — Creates a WebSocket task for the provided URL request.
- [`webSocketTask(with:protocols:)`](urlsession/websockettask(with_protocols_)~a764bd.md) — Creates a WebSocket task given a URL and an array of protocols.
- [`URLSessionWebSocketTask`](urlsessionwebsockettask.md) — A URL session task that communicates over the WebSockets protocol standard.
- [`URLSessionWebSocketDelegate`](urlsessionwebsocketdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to WebSocket tasks.
- [`NSURLSessionWebSocketMessage`](nsurlsessionwebsocketmessage.md)
