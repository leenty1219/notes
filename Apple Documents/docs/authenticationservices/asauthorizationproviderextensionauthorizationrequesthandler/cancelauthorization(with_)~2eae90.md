---
title: "cancelAuthorization(with:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequesthandler/cancelauthorization(with:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequesthandler/cancelauthorization(with:)
kind: method
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+"
---

# cancelAuthorization(with:)

*Instance Method*

Tells your request handler to cancel the authorization of the given request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+

```swift
optional func cancelAuthorization(with request: ASAuthorizationProviderExtensionAuthorizationRequest)
```

## Parameters

- `request`: The request to cancel.

## Discussion

The system calls this method on the main thread.

## See Also

### Starting or Canceling a Request

- [`beginAuthorization(with:)`](beginauthorization(with_)~f0ac48.md) — Tells your request handler to authorize the given request.
- [`ASAuthorizationProviderExtensionAuthorizationRequest`](../asauthorizationproviderextensionauthorizationrequest.md) — An authorization request that your provider extension handles.
