---
title: "authorizationURL"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/authorizationurl
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/authorizationurl
kind: property
module: Authentication Services
platforms: "macOS 27.0+"
---

# authorizationURL

*Instance Property*

**Availability:** macOS 27.0+

```swift
var authorizationURL: URL { get set }
```

## Mentioned in

- [Implementing web-based authentication with Platform Single Sign-on](../implementing-web-based-authentication.md)
- [Interpreting Platform Single Sign-on authorization scopes](../interpreting-platform-single-sign-on-authorization-scopes.md)

## Discussion

The OpenID authorization request URL.  This can be overwritten when using dynamic federation.
