---
title: "NSURLSessionWebSocketMessage"
path: /documentation/foundation/nsurlsessionwebsocketmessage
url: https://developer.apple.com/documentation/foundation/nsurlsessionwebsocketmessage
kind: class
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# NSURLSessionWebSocketMessage

*Class*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```occ
@interface NSURLSessionWebSocketMessage : NSObject
```

## Topics

### Instance Properties

- [`data`](nsurlsessionwebsocketmessage/data.md)
- [`string`](nsurlsessionwebsocketmessage/string.md)
- [`type`](nsurlsessionwebsocketmessage/type.md)

### Instance Methods

- [`initWithData:`](nsurlsessionwebsocketmessage/initwithdata_~c0ee8a.md)
- [`initWithString:`](nsurlsessionwebsocketmessage/initwithstring_~dae919.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

## See Also

### Adding WebSocket tasks to a session

- [`webSocketTask(with:)`](urlsession/websockettask(with_)-87ipz~810cc0.md) — Creates a WebSocket task for the provided URL.
- [`webSocketTask(with:)`](urlsession/websockettask(with_)-mtks~bcf77e.md) — Creates a WebSocket task for the provided URL request.
- [`webSocketTask(with:protocols:)`](urlsession/websockettask(with_protocols_)~a764bd.md) — Creates a WebSocket task given a URL and an array of protocols.
- [`URLSessionWebSocketTask`](urlsessionwebsockettask.md) — A URL session task that communicates over the WebSockets protocol standard.
- [`URLSessionWebSocketDelegate`](urlsessionwebsocketdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to WebSocket tasks.
- [`NSURLSessionWebSocketMessageType`](nsurlsessionwebsocketmessagetype.md) — An enumeration of the types of messages sent and received.
