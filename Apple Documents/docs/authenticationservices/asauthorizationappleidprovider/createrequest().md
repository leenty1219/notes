---
title: "createRequest()"
path: /documentation/authenticationservices/asauthorizationappleidprovider/createrequest()
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationappleidprovider/createrequest()
kind: method
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# createRequest()

*Instance Method*

Creates a new Apple ID authorization request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func createRequest() -> ASAuthorizationAppleIDRequest
```

## Return Value

An Apple ID authorization request that you can configure and execute.

## See Also

### Creating Requests

- [`ASAuthorizationAppleIDRequest`](../asauthorizationappleidrequest.md) — An OpenID authorization request that relies on the user’s Apple ID.
- [`ASAuthorizationOpenIDRequest`](../asauthorizationopenidrequest.md) — An OpenID authorization request.
