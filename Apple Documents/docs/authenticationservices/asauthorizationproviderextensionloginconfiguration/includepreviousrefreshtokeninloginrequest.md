---
title: "includePreviousRefreshTokenInLoginRequest"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/includepreviousrefreshtokeninloginrequest
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/includepreviousrefreshtokeninloginrequest
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# includePreviousRefreshTokenInLoginRequest

*Instance Property*

A Boolean value that indicates whether to include the previous refresh token in the authentation request.

**Availability:** macOS 13.0+

```swift
var includePreviousRefreshTokenInLoginRequest: Bool { get set }
```

## Mentioned in

- [Creating and validating a login request](../creating-and-validating-a-login-request.md)

## Discussion

If the value is `true` and there’s a `refresh_token` for the user in the SSO tokens, it’s included in the authentication request.

## See Also

### Configuring the previous refresh token

- [`previousRefreshTokenClaimName`](previousrefreshtokenclaimname.md) — The claim name for the previous single sign-on token value in the authentication request.
