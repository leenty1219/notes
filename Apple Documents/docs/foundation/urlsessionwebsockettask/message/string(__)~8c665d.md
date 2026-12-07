---
title: "URLSessionWebSocketTask.Message.string(_:)"
path: /documentation/foundation/urlsessionwebsockettask/message/string(_:)
url: https://developer.apple.com/documentation/foundation/urlsessionwebsockettask/message/string(_:)
kind: case
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# URLSessionWebSocketTask.Message.string(_:)

*Case*

A WebSocket message that contains a string.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
case string(String)
```

## Discussion

The [`URLSessionWebSocketTask`](../../urlsessionwebsockettask.md) uses UTF-8 encoding to send the message’s string.

## See Also

### Message types

- [`URLSessionWebSocketTask.Message.data(_:)`](data(__)~ebca2f.md) — A WebSocket message that contains a block of data.
