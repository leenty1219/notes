---
title: "errSSLHostNameMismatch"
path: /documentation/security/errsslhostnamemismatch
url: https://developer.apple.com/documentation/security/errsslhostnamemismatch
kind: var
module: Security
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# errSSLHostNameMismatch

*Global Variable*

The host name you connected with does not match any of the host names allowed by the certificate.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var errSSLHostNameMismatch: OSStatus { get }
```

## Discussion

This is commonly caused by an incorrect value for the [`kCFStreamSSLPeerName`](../cfnetwork/kcfstreamsslpeername.md) property within the dictionary associated with the stream’s [`kCFStreamPropertySSLSettings`](../cfnetwork/kcfstreampropertysslsettings.md) key.
