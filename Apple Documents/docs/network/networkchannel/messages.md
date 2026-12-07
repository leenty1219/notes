---
title: "messages"
path: /documentation/network/networkchannel/messages
url: https://developer.apple.com/documentation/network/networkchannel/messages
kind: property
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# messages

*Instance Property*

Receive data from a connection as an async stream.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var messages: AsyncThrowingStream<ApplicationProtocol.Message<ApplicationProtocol.ContentType>, any Error> { get }
```

## Discussion

This may be called before the connection is ready, in which case the receive requests will be enqueued until the connection is ready.
