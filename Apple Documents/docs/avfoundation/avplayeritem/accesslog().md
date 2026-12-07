---
title: "accessLog()"
path: /documentation/avfoundation/avplayeritem/accesslog()
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/accesslog()
kind: method
module: AVFoundation
platforms: "iOS 4.3+ (deprecated 27.0), iPadOS 4.3+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 1.0+ (deprecated 27.0)"
---

# accessLog()

*Instance Method*

Returns an object that represents a snapshot of the network access log.

**Availability:** iOS 4.3+ (deprecated 27.0), iPadOS 4.3+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 1.0+ (deprecated 27.0)

```swift
nonisolated func accessLog() -> AVPlayerItemAccessLog?
```

## Return Value

An object that represents a snapshot of the network access log. The returned value can be `nil`.

## Discussion

If the method returns `nil`, there is no logging information currently available for the player item.

## See Also

### Accessing logging information

- [`AVPlayerItemAccessLog`](../avplayeritemaccesslog.md) — An object used to retrieve the access log associated with a player item.
- [`AVPlayerItemAccessLogEvent`](../avplayeritemaccesslogevent.md) — A single entry in a player item’s access log.
- [`errorLog()`](errorlog().md) — Returns an object that represents a snapshot of the error log. *(deprecated)*
- [`AVPlayerItemErrorLog`](../avplayeritemerrorlog.md) — The error log associated with a player item.
- [`AVPlayerItemErrorLogEvent`](../avplayeritemerrorlogevent.md) — A single item in a player item’s error log.
