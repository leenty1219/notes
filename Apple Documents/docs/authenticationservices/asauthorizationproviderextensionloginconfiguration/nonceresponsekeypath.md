---
title: "nonceResponseKeypath"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/nonceresponsekeypath
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/nonceresponsekeypath
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# nonceResponseKeypath

*Instance Property*

The keypath in the response that contains the one-time use value.

**Availability:** macOS 13.0+

```swift
var nonceResponseKeypath: String { get set }
```

## Mentioned in

- [Obtaining a server nonce](../obtaining-a-server-nonce.md)

## Discussion

## See Also

### Configuring the server nonce

- [`customNonceRequestValues`](customnoncerequestvalues.md) — Custom values to add to the server nonce POST request body.
- [`nonceEndpointURL`](nonceendpointurl.md) — The URL to retrieve a one-time use value from the server.
- [`serverNonceClaimName`](servernonceclaimname.md) — The name of the claim to include in authentication requests.
