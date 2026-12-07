---
title: "address"
path: /documentation/corefoundation/cfsocketsignature/address
url: https://developer.apple.com/documentation/corefoundation/cfsocketsignature/address
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# address

*Instance Property*

A CFData object holding the contents of a `struct sockaddr` appropriate for the given protocol family (`struct sockaddr_in` or `struct sockaddr_in6`, for example), identifying the address of the socket.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var address: Unmanaged<CFData>!
```
