---
title: "invalidCredentialPredicate"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/invalidcredentialpredicate
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/invalidcredentialpredicate
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# invalidCredentialPredicate

*Instance Property*

The predicate string that identifies invalid credential errors.

**Availability:** macOS 13.0+

```swift
var invalidCredentialPredicate: String? { get set }
```

## Mentioned in

- [Creating a JSON Web Encryption (JWE) login response](../creating-a-json-web-encryption-jwe-login-response.md)

## Discussion

If the server returns an HTTP 400 or HTTP 401 error when authenticating, the system uses this predicate on the response body JSON. It then determines whether the error is due to an invalid password. If this predicate is `nil`, an HTTP 401 error indicates an invalid credential.

## See Also

### Obtaining the recommended configuration

- [`accountDisplayName`](accountdisplayname.md) — The display name for the account.
