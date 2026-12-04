---
title: "authorizedScopes"
path: /documentation/authenticationservices/asauthorizationsinglesignoncredential/authorizedscopes
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationsinglesignoncredential/authorizedscopes
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# authorizedScopes

*Instance Property*

The contact information the user authorized your app to access.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
var authorizedScopes: [ASAuthorization.Scope] { get }
```

## See Also

### Identifying a User

- [`identityToken`](identitytoken.md) — A JSON Web Token (JWT) that securely communicates information about the user to your app.
- [`accessToken`](accesstoken.md) — An access token used to get an identity token.
- [`state`](state.md) — An arbitrary string that your app provided to the request that generated this credential.
