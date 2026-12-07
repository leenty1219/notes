---
title: "identityToken"
path: /documentation/authenticationservices/asauthorizationsinglesignoncredential/identitytoken
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationsinglesignoncredential/identitytoken
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# identityToken

*Instance Property*

A JSON Web Token (JWT) that securely communicates information about the user to your app.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
var identityToken: Data? { get }
```

## See Also

### Identifying a User

- [`accessToken`](accesstoken.md) — An access token used to get an identity token.
- [`state`](state.md) — An arbitrary string that your app provided to the request that generated this credential.
- [`authorizedScopes`](authorizedscopes.md) — The contact information the user authorized your app to access.
