---
title: "createRequest()"
path: /documentation/authenticationservices/asauthorizationpasswordprovider/createrequest()
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpasswordprovider/createrequest()
kind: method
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 15.0+, visionOS 1.0+, watchOS 6.0+"
---

# createRequest()

*Instance Method*

Creates a new password authorization request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 15.0+, visionOS 1.0+, watchOS 6.0+

```swift
func createRequest() -> ASAuthorizationPasswordRequest
```

## Return Value

A password authorization request that you can execute with an instance of [`ASAuthorizationController`](../asauthorizationcontroller.md).

## See Also

### Creating Requests

- [`ASAuthorizationPasswordRequest`](../asauthorizationpasswordrequest.md) — An authorization request that uses credentials stored in the keychain.
