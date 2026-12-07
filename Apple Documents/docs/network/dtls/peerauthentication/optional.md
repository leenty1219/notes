---
title: "DTLS.PeerAuthentication.optional"
path: /documentation/network/dtls/peerauthentication/optional
url: https://developer.apple.com/documentation/network/dtls/peerauthentication/optional
kind: case
module: Network
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# DTLS.PeerAuthentication.optional

*Case*

Requests the peer certificate, but if none is provided, proceed with the connection.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
case optional
```

## Discussion

This is for servers. Clients will ignore this option.
