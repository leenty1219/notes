---
title: "closeRead()"
path: /documentation/foundation/urlsessionstreamtask/closeread()
url: https://developer.apple.com/documentation/foundation/urlsessionstreamtask/closeread()
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# closeRead()

*Instance Method*

Completes any enqueued reads and writes, and then closes the read side of the underlying socket.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func closeRead()
```

## Discussion

You may continue to write data using the [`write(_:timeout:completionHandler:)`](write(__timeout_completionhandler_)~fe3615.md) method after calling this method. Any calls to [`readData(ofMinLength:maxLength:timeout:completionHandler:)`](readdata(ofminlength_maxlength_timeout_completionhandler_)~ebb803.md) after calling this method will result in an error.

## See Also

### Closing read and write sockets

- [`closeWrite()`](closewrite().md) — Completes any enqueued reads and writes, and then closes the write side of the underlying socket.
