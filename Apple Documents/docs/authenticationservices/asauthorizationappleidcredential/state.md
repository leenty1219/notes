---
title: "state"
path: /documentation/authenticationservices/asauthorizationappleidcredential/state
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationappleidcredential/state
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# state

*Instance Property*

An arbitrary string that your app provides to the request that generates the credential.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var state: String? { get }
```

## See Also

### Identifying a User

- [`identityToken`](identitytoken.md) — A JSON Web Token (JWT) that securely communicates information about the user to the app.
- [`authorizationCode`](authorizationcode.md) — A token that the app uses to interact with the server.
- [`user`](user.md) — An identifier for the authenticated user.
