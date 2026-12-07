---
title: "setCustomAssertionRequestBodyClaims(_:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/setcustomassertionrequestbodyclaims(_:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/setcustomassertionrequestbodyclaims(_:)
kind: method
module: Authentication Services
platforms: "macOS 13.0+"
---

# setCustomAssertionRequestBodyClaims(_:)

*Instance Method*

Adds the custom claims to the embedded assertion request body.

**Availability:** macOS 13.0+

```swift
func setCustomAssertionRequestBodyClaims(_ claims: [String : Any]) throws
```

## Parameters

- `claims`: The claims to add. The request must serialize as valid JSON for the system to accept it.

## See Also

### Customizing the authentication request

- [`setCustomAssertionRequestHeaderClaims(_:)`](setcustomassertionrequestheaderclaims(__)~6765df.md) — Adds the custom claims to the embedded assertion request header.
- [`setCustomLoginRequestBodyClaims(_:)`](setcustomloginrequestbodyclaims(__)~27b791.md) — Adds the custom claims to the login request body.
- [`setCustomLoginRequestHeaderClaims(_:)`](setcustomloginrequestheaderclaims(__)~cc2e7c.md) — Adds the custom claims to the login request header.
- [`additionalScopes`](additionalscopes.md) — A set of extra scopes to add to the base for the authentication request.
- [`customLoginRequestValues`](customloginrequestvalues.md) — Provider-supplied values to add to the login POST request body.
- [`kerberosTicketMappings`](kerberosticketmappings.md) — The set of ticket mappings the system uses to import Kerberos tickets from the single sign-on token.
