---
title: "additionalScopes"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/additionalscopes
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/additionalscopes
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# additionalScopes

*Instance Property*

A set of extra scopes to add to the base for the authentication request.

**Availability:** macOS 13.0+

```swift
var additionalScopes: String { get set }
```

## Mentioned in

- [Creating a refresh request](../creating-a-refresh-request.md)
- [Creating an embedded assertion](../creating-an-embedded-assertion.md)
- [Creating an encrypted embedded assertion](../creating-an-encrypted-embedded-assertion.md)
- [Creating and validating a login request](../creating-and-validating-a-login-request.md)

## Discussion

The base value is `openid offline_access`. The system appends any additional values. The default additional scope is `urn:apple:platformsso`.

## See Also

### Customizing the authentication request

- [`setCustomAssertionRequestBodyClaims(_:)`](setcustomassertionrequestbodyclaims(__)~0a81d9.md) — Adds the custom claims to the embedded assertion request body.
- [`setCustomAssertionRequestHeaderClaims(_:)`](setcustomassertionrequestheaderclaims(__)~6765df.md) — Adds the custom claims to the embedded assertion request header.
- [`setCustomLoginRequestBodyClaims(_:)`](setcustomloginrequestbodyclaims(__)~27b791.md) — Adds the custom claims to the login request body.
- [`setCustomLoginRequestHeaderClaims(_:)`](setcustomloginrequestheaderclaims(__)~cc2e7c.md) — Adds the custom claims to the login request header.
- [`customLoginRequestValues`](customloginrequestvalues.md) — Provider-supplied values to add to the login POST request body.
- [`kerberosTicketMappings`](kerberosticketmappings.md) — The set of ticket mappings the system uses to import Kerberos tickets from the single sign-on token.
