---
title: "host"
path: /documentation/foundation/urlprotectionspace/host
url: https://developer.apple.com/documentation/foundation/urlprotectionspace/host
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# host

*Instance Property*

The receiver’s host.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var host: String { get }
```

## Mentioned in

- [Performing manual server trust authentication](../performing-manual-server-trust-authentication.md)

## See Also

### Getting protection space properties

- [`authenticationMethod`](authenticationmethod.md) — The authentication method used by the receiver.
- [`distinguishedNames`](distinguishednames.md) — The acceptable certificate-issuing authorities for client certificate authentication.
- [`port`](port.md) — The receiver’s port.
- [`protocol`](protocol.md) — The receiver’s protocol.
- [`proxyType`](proxytype.md) — The receiver’s proxy type.
- [`realm`](realm.md) — The receiver’s authentication realm
- [`receivesCredentialSecurely`](receivescredentialsecurely.md) — A Boolean value that indicates whether the credentials for the protection space can be sent securely.
- [`serverTrust`](servertrust.md) — A representation of the server’s SSL transaction state.
