---
title: "datagrams"
path: /documentation/network/networkconnection/datagrams
url: https://developer.apple.com/documentation/network/networkconnection/datagrams
kind: property
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# datagrams

*Instance Property*

Access connection-wide unreliable datagrams over QUIC. Subsequent accesses to this object will return the same reference. All incoming datagrams for the entire QUIC connection will be received on this `SubConnection` once invoked.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
final var datagrams: QUIC.Datagrams<QUICDatagram> { get async throws }
```
