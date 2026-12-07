---
title: "createRequest()"
path: /documentation/authenticationservices/asauthorizationsinglesignonprovider/createrequest()
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationsinglesignonprovider/createrequest()
kind: method
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# createRequest()

*Instance Method*

Creates a single sign-on (SSO) authorization request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
func createRequest() -> ASAuthorizationSingleSignOnRequest
```

## Return Value

A single sign-on (SSO) authorization request.

## See Also

### Creating Authorization Requests

- [`canPerformAuthorization`](canperformauthorization.md) — A Boolean value that indicates if the provider is capable of performing authorization within a given configuration.
- [`ASAuthorizationSingleSignOnRequest`](../asauthorizationsinglesignonrequest.md) — An OpenID authorization request that provides single sign-on (SSO) functionality.
- [`ASAuthorizationOpenIDRequest`](../asauthorizationopenidrequest.md) — An OpenID authorization request.
