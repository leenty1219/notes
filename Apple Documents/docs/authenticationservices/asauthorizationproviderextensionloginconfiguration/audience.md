---
title: "audience"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/audience
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/audience
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# audience

*Instance Property*

The audience for validation and requests.

**Availability:** macOS 13.0+

```swift
var audience: String { get set }
```

## Mentioned in

- [Supporting key requests and key exchange requests](../supporting-key-requests-and-key-exchange-requests.md)
- [Creating an embedded assertion](../creating-an-embedded-assertion.md)
- [Creating an encrypted embedded assertion](../creating-an-encrypted-embedded-assertion.md)

## See Also

### Obtaining the required configuration

- [`clientID`](clientid.md) — The identifier for the client at the identity provider.
- [`jwksEndpointURL`](jwksendpointurl.md) — The JSON Web Key Set endpoint URL for keys.
- [`tokenEndpointURL`](tokenendpointurl.md) — The token endpoint URL for login requests.
- [`issuer`](issuer.md) — The issuer of the identity token that the identity provider returns.
