---
title: "previousRefreshTokenClaimName"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/previousrefreshtokenclaimname
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/previousrefreshtokenclaimname
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# previousRefreshTokenClaimName

*Instance Property*

The claim name for the previous single sign-on token value in the authentication request.

**Availability:** macOS 13.0+

```swift
var previousRefreshTokenClaimName: String { get set }
```

## Mentioned in

- [Creating and validating a login request](../creating-and-validating-a-login-request.md)

## See Also

### Configuring the previous refresh token

- [`includePreviousRefreshTokenInLoginRequest`](includepreviousrefreshtokeninloginrequest.md) — A Boolean value that indicates whether to include the previous refresh token in the authentation request.
