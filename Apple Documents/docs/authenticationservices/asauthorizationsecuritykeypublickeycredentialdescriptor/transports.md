---
title: "transports"
path: /documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialdescriptor/transports
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialdescriptor/transports
kind: property
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# transports

*Instance Property*

The array of transport types.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
var transports: [ASAuthorizationSecurityKeyPublicKeyCredentialDescriptor.Transport] { get set }
```

## See Also

### Creating the descriptor

- [`init(credentialID:transports:)`](init(credentialid_transports_)~8008c0.md) — Creates the object with the credential ID and the array of transports.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialDescriptor.Transport`](transport.md) — A structure that defines the security key credential transport type.
