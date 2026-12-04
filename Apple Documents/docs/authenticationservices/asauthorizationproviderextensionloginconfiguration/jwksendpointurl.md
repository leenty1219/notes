---
title: "jwksEndpointURL"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/jwksendpointurl
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/jwksendpointurl
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# jwksEndpointURL

*Instance Property*

The JSON Web Key Set endpoint URL for keys.

**Availability:** macOS 13.0+

```swift
var jwksEndpointURL: URL { get set }
```

## Mentioned in

- [Processing the JSON Web Encryption (JWE) login response](../processing-the-json-web-encryption-jwe-login-response.md)

## See Also

### Obtaining the required configuration

- [`audience`](audience.md) — The audience for validation and requests.
- [`clientID`](clientid.md) — The identifier for the client at the identity provider.
- [`tokenEndpointURL`](tokenendpointurl.md) — The token endpoint URL for login requests.
- [`issuer`](issuer.md) — The issuer of the identity token that the identity provider returns.
