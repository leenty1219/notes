---
title: "tokenEndpointURL"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/tokenendpointurl
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/tokenendpointurl
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# tokenEndpointURL

*Instance Property*

The token endpoint URL for login requests.

**Availability:** macOS 13.0+

```swift
var tokenEndpointURL: URL { get set }
```

## Mentioned in

- [Interpreting Platform Single Sign-on authorization scopes](../interpreting-platform-single-sign-on-authorization-scopes.md)

## See Also

### Obtaining the required configuration

- [`audience`](audience.md) — The audience for validation and requests.
- [`clientID`](clientid.md) — The identifier for the client at the identity provider.
- [`jwksEndpointURL`](jwksendpointurl.md) — The JSON Web Key Set endpoint URL for keys.
- [`issuer`](issuer.md) — The issuer of the identity token that the identity provider returns.
