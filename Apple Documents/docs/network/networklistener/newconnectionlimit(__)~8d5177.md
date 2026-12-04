---
title: "newConnectionLimit(_:)"
path: /documentation/network/networklistener/newconnectionlimit(_:)
url: https://developer.apple.com/documentation/network/networklistener/newconnectionlimit(_:)
kind: method
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# newConnectionLimit(_:)

*Instance Method*

Configure the listener’s new connection limit.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
final func newConnectionLimit(_ limit: Int) -> Self
```

## Parameters

- `limit`: The new connection limit.

## Discussion

Use the value NWListener.InfiniteConnectionLimit to disable connection limits.

If the value is not NWListener.InfiniteConnectionLimit, the value will be decremented by 1 every time a new connection is received. When the value reaches 0, the new connection handler will no longer be invoked until the the limit is increased.
