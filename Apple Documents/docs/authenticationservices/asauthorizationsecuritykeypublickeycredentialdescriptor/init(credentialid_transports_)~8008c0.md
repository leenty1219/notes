---
title: "init(credentialID:transports:)"
path: /documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialdescriptor/init(credentialid:transports:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialdescriptor/init(credentialid:transports:)
kind: init
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# init(credentialID:transports:)

*Initializer*

Creates the object with the credential ID and the array of transports.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
init(credentialID: Data, transports allowedTransports: [ASAuthorizationSecurityKeyPublicKeyCredentialDescriptor.Transport])
```

## Parameters

- `credentialID`: The credential identifier.
- `allowedTransports`: The array of allowed transports.

## See Also

### Creating the descriptor

- [`transports`](transports.md) — The array of transport types.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialDescriptor.Transport`](transport.md) — A structure that defines the security key credential transport type.
