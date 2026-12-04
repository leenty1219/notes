---
title: "customLoginRequestValues"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/customloginrequestvalues
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/customloginrequestvalues
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# customLoginRequestValues

*Instance Property*

Provider-supplied values to add to the login POST request body.

**Availability:** macOS 13.0+

```swift
var customLoginRequestValues: [URLQueryItem] { get set }
```

## Mentioned in

- [Creating and validating a login request](../creating-and-validating-a-login-request.md)

## See Also

### Customizing the authentication request

- [`setCustomAssertionRequestBodyClaims(_:)`](setcustomassertionrequestbodyclaims(__)~0a81d9.md) — Adds the custom claims to the embedded assertion request body.
- [`setCustomAssertionRequestHeaderClaims(_:)`](setcustomassertionrequestheaderclaims(__)~6765df.md) — Adds the custom claims to the embedded assertion request header.
- [`setCustomLoginRequestBodyClaims(_:)`](setcustomloginrequestbodyclaims(__)~27b791.md) — Adds the custom claims to the login request body.
- [`setCustomLoginRequestHeaderClaims(_:)`](setcustomloginrequestheaderclaims(__)~cc2e7c.md) — Adds the custom claims to the login request header.
- [`additionalScopes`](additionalscopes.md) — A set of extra scopes to add to the base for the authentication request.
- [`kerberosTicketMappings`](kerberosticketmappings.md) — The set of ticket mappings the system uses to import Kerberos tickets from the single sign-on token.
