---
title: "user"
path: /documentation/authenticationservices/asauthorizationappleidcredential/user
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationappleidcredential/user
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# user

*Instance Property*

An identifier for the authenticated user.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var user: String { get }
```

## See Also

### Identifying a User

- [`identityToken`](identitytoken.md) — A JSON Web Token (JWT) that securely communicates information about the user to the app.
- [`authorizationCode`](authorizationcode.md) — A token that the app uses to interact with the server.
- [`state`](state.md) — An arbitrary string that your app provides to the request that generates the credential.
