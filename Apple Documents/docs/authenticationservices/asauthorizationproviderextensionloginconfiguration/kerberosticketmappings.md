---
title: "kerberosTicketMappings"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/kerberosticketmappings
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/kerberosticketmappings
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# kerberosTicketMappings

*Instance Property*

The set of ticket mappings the system uses to import Kerberos tickets from the single sign-on token.

**Availability:** macOS 13.0+

```swift
var kerberosTicketMappings: [ASAuthorizationProviderExtensionKerberosMapping] { get set }
```

## Mentioned in

- [Creating a JSON Web Encryption (JWE) login response](../creating-a-json-web-encryption-jwe-login-response.md)

## See Also

### Customizing the authentication request

- [`setCustomAssertionRequestBodyClaims(_:)`](setcustomassertionrequestbodyclaims(__)~0a81d9.md) — Adds the custom claims to the embedded assertion request body.
- [`setCustomAssertionRequestHeaderClaims(_:)`](setcustomassertionrequestheaderclaims(__)~6765df.md) — Adds the custom claims to the embedded assertion request header.
- [`setCustomLoginRequestBodyClaims(_:)`](setcustomloginrequestbodyclaims(__)~27b791.md) — Adds the custom claims to the login request body.
- [`setCustomLoginRequestHeaderClaims(_:)`](setcustomloginrequestheaderclaims(__)~cc2e7c.md) — Adds the custom claims to the login request header.
- [`additionalScopes`](additionalscopes.md) — A set of extra scopes to add to the base for the authentication request.
- [`customLoginRequestValues`](customloginrequestvalues.md) — Provider-supplied values to add to the login POST request body.
