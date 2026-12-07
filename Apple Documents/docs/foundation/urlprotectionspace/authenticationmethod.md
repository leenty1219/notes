---
title: "authenticationMethod"
path: /documentation/foundation/urlprotectionspace/authenticationmethod
url: https://developer.apple.com/documentation/foundation/urlprotectionspace/authenticationmethod
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# authenticationMethod

*Instance Property*

The authentication method used by the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var authenticationMethod: String { get }
```

## Mentioned in

- [Performing manual server trust authentication](../performing-manual-server-trust-authentication.md)

## Discussion

The supported authentication methods are listed in [NSURLProtectionSpace authentication method constants](../nsurlprotectionspace-authentication-method-constants.md).

## See Also

### Getting protection space properties

- [`distinguishedNames`](distinguishednames.md) — The acceptable certificate-issuing authorities for client certificate authentication.
- [`host`](host.md) — The receiver’s host.
- [`port`](port.md) — The receiver’s port.
- [`protocol`](protocol.md) — The receiver’s protocol.
- [`proxyType`](proxytype.md) — The receiver’s proxy type.
- [`realm`](realm.md) — The receiver’s authentication realm
- [`receivesCredentialSecurely`](receivescredentialsecurely.md) — A Boolean value that indicates whether the credentials for the protection space can be sent securely.
- [`serverTrust`](servertrust.md) — A representation of the server’s SSL transaction state.
