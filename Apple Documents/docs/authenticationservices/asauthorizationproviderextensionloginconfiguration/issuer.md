---
title: "issuer"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/issuer
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/issuer
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# issuer

*Instance Property*

The issuer of the identity token that the identity provider returns.

**Availability:** macOS 13.0+

```swift
var issuer: String { get }
```

## Mentioned in

- [Processing the JSON Web Encryption (JWE) login response](../processing-the-json-web-encryption-jwe-login-response.md)

## See Also

### Obtaining the required configuration

- [`audience`](audience.md) — The audience for validation and requests.
- [`clientID`](clientid.md) — The identifier for the client at the identity provider.
- [`jwksEndpointURL`](jwksendpointurl.md) — The JSON Web Key Set endpoint URL for keys.
- [`tokenEndpointURL`](tokenendpointurl.md) — The token endpoint URL for login requests.
