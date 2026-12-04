---
title: "localIdentity(_:)"
path: /documentation/network/dtls/localidentity(_:)
url: https://developer.apple.com/documentation/network/dtls/localidentity(_:)
kind: method
module: Network
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# localIdentity(_:)

*Instance Method*

Set the local identity DTLS uses during the handshake.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func localIdentity(_ identity: sec_identity_t) -> DTLS
```

## Parameters

- `identity`: The local identity to be used during the DTLS handshake.
