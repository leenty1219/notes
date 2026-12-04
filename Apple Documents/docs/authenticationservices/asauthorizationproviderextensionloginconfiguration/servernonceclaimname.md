---
title: "serverNonceClaimName"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/servernonceclaimname
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/servernonceclaimname
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# serverNonceClaimName

*Instance Property*

The name of the claim to include in authentication requests.

**Availability:** macOS 13.0+

```swift
var serverNonceClaimName: String { get set }
```

## Mentioned in

- [Creating an embedded assertion](../creating-an-embedded-assertion.md)
- [Supporting key requests and key exchange requests](../supporting-key-requests-and-key-exchange-requests.md)
- [Creating a refresh request](../creating-a-refresh-request.md)
- [Creating an encrypted embedded assertion](../creating-an-encrypted-embedded-assertion.md)
- [Creating and validating a login request](../creating-and-validating-a-login-request.md)

## Discussion

The default value is `request_nonce`.

## See Also

### Configuring the server nonce

- [`customNonceRequestValues`](customnoncerequestvalues.md) — Custom values to add to the server nonce POST request body.
- [`nonceEndpointURL`](nonceendpointurl.md) — The URL to retrieve a one-time use value from the server.
- [`nonceResponseKeypath`](nonceresponsekeypath.md) — The keypath in the response that contains the one-time use value.
