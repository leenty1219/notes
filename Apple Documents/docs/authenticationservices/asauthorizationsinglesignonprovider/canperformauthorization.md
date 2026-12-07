---
title: "canPerformAuthorization"
path: /documentation/authenticationservices/asauthorizationsinglesignonprovider/canperformauthorization
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationsinglesignonprovider/canperformauthorization
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# canPerformAuthorization

*Instance Property*

A Boolean value that indicates if the provider is capable of performing authorization within a given configuration.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
var canPerformAuthorization: Bool { get }
```

## See Also

### Creating Authorization Requests

- [`createRequest()`](createrequest().md) — Creates a single sign-on (SSO) authorization request.
- [`ASAuthorizationSingleSignOnRequest`](../asauthorizationsinglesignonrequest.md) — An OpenID authorization request that provides single sign-on (SSO) functionality.
- [`ASAuthorizationOpenIDRequest`](../asauthorizationopenidrequest.md) — An OpenID authorization request.
