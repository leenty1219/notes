---
title: "init(clientID:issuer:tokenEndpointURL:jwksEndpointURL:audience:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/init(clientid:issuer:tokenendpointurl:jwksendpointurl:audience:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/init(clientid:issuer:tokenendpointurl:jwksendpointurl:audience:)
kind: init
module: Authentication Services
platforms: "macOS 13.0+"
---

# init(clientID:issuer:tokenEndpointURL:jwksEndpointURL:audience:)

*Initializer*

Creates a configuration with the required values.

**Availability:** macOS 13.0+

```swift
init(clientID: String, issuer: String, tokenEndpointURL: URL, jwksEndpointURL: URL, audience: String?)
```

## Parameters

- `clientID`: The OAuth `client_id` for the login.
- `issuer`: The OAuth `issuer` for validating the token.
- `tokenEndpointURL`: The token endpoint for login.
- `jwksEndpointURL`: The URL that retrieves the JSON Web Key Set (JWKS).
- `audience`: The OAuth `audence` for embedded assertions.

## See Also

### Creating the configuration

- [`configuration(openIDConfigurationURL:clientID:issuer:completion:)`](configuration(openidconfigurationurl_clientid_issuer_completion_)~924d07.md) — Creates a login configuration using the OpenID configuration.
