---
title: "customNonceRequestValues"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/customnoncerequestvalues
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/customnoncerequestvalues
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# customNonceRequestValues

*Instance Property*

Custom values to add to the server nonce POST request body.

**Availability:** macOS 13.0+

```swift
var customNonceRequestValues: [URLQueryItem] { get set }
```

## Mentioned in

- [Obtaining a server nonce](../obtaining-a-server-nonce.md)

## See Also

### Configuring the server nonce

- [`nonceEndpointURL`](nonceendpointurl.md) — The URL to retrieve a one-time use value from the server.
- [`nonceResponseKeypath`](nonceresponsekeypath.md) — The keypath in the response that contains the one-time use value.
- [`serverNonceClaimName`](servernonceclaimname.md) — The name of the claim to include in authentication requests.
