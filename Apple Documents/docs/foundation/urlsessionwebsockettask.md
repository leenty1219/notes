---
title: "URLSessionWebSocketTask"
path: /documentation/foundation/urlsessionwebsockettask
url: https://developer.apple.com/documentation/foundation/urlsessionwebsockettask
kind: class
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# URLSessionWebSocketTask

*Class*

A URL session task that communicates over the WebSockets protocol standard.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class URLSessionWebSocketTask
```

## Overview

[`URLSessionWebSocketTask`](urlsessionwebsockettask.md) is a concrete subclass of [`URLSessionTask`](urlsessiontask.md) that provides a message-oriented transport protocol over TCP and TLS in the form of WebSocket framing. It follows the WebSocket Protocol defined in [RFC 6455](https://tools.ietf.org/html/rfc6455).

You create a [`URLSessionWebSocketTask`](urlsessionwebsockettask.md) with either a `ws:` or `wss:` URL. When creating the task, you can also provide a list of protocols to advertise during the handshake phase. Once the handshake completes, your app receives notifications through the session’s [`delegate`](urlsession/delegate.md).

You send data with [`send(_:completionHandler:)`](urlsessionwebsockettask/send(__completionhandler_)~17f458.md) and receive data with [`receive(completionHandler:)`](urlsessionwebsockettask/receive(completionhandler_)~044964.md). The task performs reads and writes asynchronously, and allows you to send and receive messages that contain both binary frames and UTF-8 encoded text frames. The task enqueues any reads or writes you perform prior to the handshake’s completion, and executes them after the handshake completes.

[`URLSessionWebSocketTask`](urlsessionwebsockettask.md) supports redirection and authentication like other types of tasks do, using the methods in [`URLSessionTaskDelegate`](urlsessiontaskdelegate.md). The WebSocket task calls the redirection and authentication delegate methods prior to completing the handshake. The WebSocket task also supports cookies, by storing cookies to the session configuration’s [`httpCookieStorage`](urlsessionconfiguration/httpcookiestorage.md), and attaches cookies to outgoing HTTP handshake requests.

> **Note**
>
>  watchOS supports [`URLSessionWebSocketTask`](urlsessionwebsockettask.md) for specific use cases. For more details, see [TN3135: Low-level networking on watchOS](../technotes/tn3135-low-level-networking-on-watchos.md).

## Topics

### Sending and receiving data

- [`send(_:completionHandler:)`](urlsessionwebsockettask/send(__completionhandler_)~17f458.md) — Sends a WebSocket message, receiving the result in a completion handler.
- [`URLSessionWebSocketTask.Message`](urlsessionwebsockettask/message.md) — An enumeration of the types of messages sent and received.
- [`receive(completionHandler:)`](urlsessionwebsockettask/receive(completionhandler_)~044964.md) — Reads a WebSocket message once all the frames of the message are available.
- [`maximumMessageSize`](urlsessionwebsockettask/maximummessagesize.md) — The maximum number of bytes to buffer before the receive call fails with an error.

### Sending ping frames

- [`sendPing(pongReceiveHandler:)`](urlsessionwebsockettask/sendping(pongreceivehandler_)~339559.md) — Sends a ping frame from the client side, with a closure to receive the pong from the server endpoint.

### Closing the connection

- [`cancel(with:reason:)`](urlsessionwebsockettask/cancel(with_reason_)~de1b8a.md) — Sends a close frame with the given close code and optional close reason.
- [`closeCode`](urlsessionwebsockettask/closecode-swift.property.md) — A code that indicates the reason a connection closed.
- [`URLSessionWebSocketTask.CloseCode`](urlsessionwebsockettask/closecode-swift.enum.md) — A code that indicates why a WebSocket connection closed.
- [`closeReason`](urlsessionwebsockettask/closereason.md) — A block of data that provides further information about why a connection closed.

### Instance Methods

- [`receive()`](urlsessionwebsockettask/receive().md)
- [`send(_:)`](urlsessionwebsockettask/send(__)~7c4fd8.md)

## Relationships

### Inherits From

- [`URLSessionTask`](urlsessiontask.md) — A task, like downloading a specific resource, performed in a URL session.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`ProgressReporting`](progressreporting.md) — An interface for objects that report progress using a single progress instance.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Adding WebSocket tasks to a session

- [`webSocketTask(with:)`](urlsession/websockettask(with_)-87ipz~810cc0.md) — Creates a WebSocket task for the provided URL.
- [`webSocketTask(with:)`](urlsession/websockettask(with_)-mtks~bcf77e.md) — Creates a WebSocket task for the provided URL request.
- [`webSocketTask(with:protocols:)`](urlsession/websockettask(with_protocols_)~a764bd.md) — Creates a WebSocket task given a URL and an array of protocols.
- [`URLSessionWebSocketDelegate`](urlsessionwebsocketdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to WebSocket tasks.
