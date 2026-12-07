---
title: "proxyType"
path: /documentation/foundation/urlprotectionspace/proxytype
url: https://developer.apple.com/documentation/foundation/urlprotectionspace/proxytype
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# proxyType

*Instance Property*

The receiver’s proxy type.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var proxyType: String? { get }
```

## Discussion

This value is `nil` if the receiver does not represent a proxy protection space. The supported proxy types are listed in [NSURLProtectionSpace proxy types](../nsurlprotectionspace-proxy-types.md).

## See Also

### Getting protection space properties

- [`authenticationMethod`](authenticationmethod.md) — The authentication method used by the receiver.
- [`distinguishedNames`](distinguishednames.md) — The acceptable certificate-issuing authorities for client certificate authentication.
- [`host`](host.md) — The receiver’s host.
- [`port`](port.md) — The receiver’s port.
- [`protocol`](protocol.md) — The receiver’s protocol.
- [`realm`](realm.md) — The receiver’s authentication realm
- [`receivesCredentialSecurely`](receivescredentialsecurely.md) — A Boolean value that indicates whether the credentials for the protection space can be sent securely.
- [`serverTrust`](servertrust.md) — A representation of the server’s SSL transaction state.
