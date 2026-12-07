---
title: "authorizationCode"
path: /documentation/authenticationservices/asauthorizationappleidcredential/authorizationcode
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationappleidcredential/authorizationcode
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# authorizationCode

*Instance Property*

A token that the app uses to interact with the server.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var authorizationCode: Data? { get }
```

## Discussion

Your app uses this short-lived token as proof that it has authorization to interact with the server.

The system encodes the object as a string using [`NSUTF8StringEncoding`](../../foundation/nsutf8stringencoding.md).

## See Also

### Identifying a User

- [`identityToken`](identitytoken.md) — A JSON Web Token (JWT) that securely communicates information about the user to the app.
- [`state`](state.md) — An arbitrary string that your app provides to the request that generates the credential.
- [`user`](user.md) — An identifier for the authenticated user.
