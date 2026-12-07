---
title: "nonceEndpointURL"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/nonceendpointurl
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/nonceendpointurl
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# nonceEndpointURL

*Instance Property*

The URL to retrieve a one-time use value from the server.

**Availability:** macOS 13.0+

```swift
var nonceEndpointURL: URL { get set }
```

## Mentioned in

- [Obtaining a server nonce](../obtaining-a-server-nonce.md)

## Discussion

The value of this property defaults to [`tokenEndpointURL`](tokenendpointurl.md).

## See Also

### Configuring the server nonce

- [`customNonceRequestValues`](customnoncerequestvalues.md) — Custom values to add to the server nonce POST request body.
- [`nonceResponseKeypath`](nonceresponsekeypath.md) — The keypath in the response that contains the one-time use value.
- [`serverNonceClaimName`](servernonceclaimname.md) — The name of the claim to include in authentication requests.
