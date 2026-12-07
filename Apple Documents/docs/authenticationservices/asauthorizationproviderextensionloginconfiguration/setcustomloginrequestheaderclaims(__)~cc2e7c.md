---
title: "setCustomLoginRequestHeaderClaims(_:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/setcustomloginrequestheaderclaims(_:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/setcustomloginrequestheaderclaims(_:)
kind: method
module: Authentication Services
platforms: "macOS 13.0+"
---

# setCustomLoginRequestHeaderClaims(_:)

*Instance Method*

Adds the custom claims to the login request header.

**Availability:** macOS 13.0+

```swift
func setCustomLoginRequestHeaderClaims(_ claims: [String : Any]) throws
```

## Parameters

- `claims`: The claims to add. The request must serialize as valid JSON for the system to accept it.

## See Also

### Customizing the authentication request

- [`setCustomAssertionRequestBodyClaims(_:)`](setcustomassertionrequestbodyclaims(__)~0a81d9.md) — Adds the custom claims to the embedded assertion request body.
- [`setCustomAssertionRequestHeaderClaims(_:)`](setcustomassertionrequestheaderclaims(__)~6765df.md) — Adds the custom claims to the embedded assertion request header.
- [`setCustomLoginRequestBodyClaims(_:)`](setcustomloginrequestbodyclaims(__)~27b791.md) — Adds the custom claims to the login request body.
- [`additionalScopes`](additionalscopes.md) — A set of extra scopes to add to the base for the authentication request.
- [`customLoginRequestValues`](customloginrequestvalues.md) — Provider-supplied values to add to the login POST request body.
- [`kerberosTicketMappings`](kerberosticketmappings.md) — The set of ticket mappings the system uses to import Kerberos tickets from the single sign-on token.
