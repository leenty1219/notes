---
title: "setCustomAssertionRequestHeaderClaims(_:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/setcustomassertionrequestheaderclaims(_:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/setcustomassertionrequestheaderclaims(_:)
kind: method
module: Authentication Services
platforms: "macOS 13.0+"
---

# setCustomAssertionRequestHeaderClaims(_:)

*Instance Method*

Adds the custom claims to the embedded assertion request header.

**Availability:** macOS 13.0+

```swift
func setCustomAssertionRequestHeaderClaims(_ claims: [String : Any]) throws
```

## Parameters

- `claims`: The claims to add. The request must serialize as valid JSON for the system to accept it.

## See Also

### Customizing the authentication request

- [`setCustomAssertionRequestBodyClaims(_:)`](setcustomassertionrequestbodyclaims(__)~0a81d9.md) — Adds the custom claims to the embedded assertion request body.
- [`setCustomLoginRequestBodyClaims(_:)`](setcustomloginrequestbodyclaims(__)~27b791.md) — Adds the custom claims to the login request body.
- [`setCustomLoginRequestHeaderClaims(_:)`](setcustomloginrequestheaderclaims(__)~cc2e7c.md) — Adds the custom claims to the login request header.
- [`additionalScopes`](additionalscopes.md) — A set of extra scopes to add to the base for the authentication request.
- [`customLoginRequestValues`](customloginrequestvalues.md) — Provider-supplied values to add to the login POST request body.
- [`kerberosTicketMappings`](kerberosticketmappings.md) — The set of ticket mappings the system uses to import Kerberos tickets from the single sign-on token.
