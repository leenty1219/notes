---
title: "closeCode"
path: /documentation/foundation/urlsessionwebsockettask/closecode-swift.property
url: https://developer.apple.com/documentation/foundation/urlsessionwebsockettask/closecode-swift.property
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# closeCode

*Instance Property*

A code that indicates the reason a connection closed.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var closeCode: URLSessionWebSocketTask.CloseCode { get }
```

## Discussion

You can retrieve the close code at any time. When the task is not yet closed, this value is [`URLSessionWebSocketTask.CloseCode.invalid`](closecode-swift.enum/invalid.md).

## See Also

### Closing the connection

- [`cancel(with:reason:)`](cancel(with_reason_)~de1b8a.md) — Sends a close frame with the given close code and optional close reason.
- [`URLSessionWebSocketTask.CloseCode`](closecode-swift.enum.md) — A code that indicates why a WebSocket connection closed.
- [`closeReason`](closereason.md) — A block of data that provides further information about why a connection closed.
