---
title: "receive(atLeast:atMost:)"
path: /documentation/network/networkchannel/receive(atleast:atmost:)
url: https://developer.apple.com/documentation/network/networkchannel/receive(atleast:atmost:)
kind: method
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# receive(atLeast:atMost:)

*Instance Method*

Receive data from a connection

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func receive(atLeast: Int = 1, atMost: Int) async throws -> ApplicationProtocol.Message<Data>
```

## Parameters

- `atLeast`: The minimum length to receive from the connection, until the content is complete.
- `atMost`: The maximum length to receive from the connection in a single completion.

## Discussion

This may be called before the connection is ready, in which case the receive request will be enqueued until the connection is ready.
