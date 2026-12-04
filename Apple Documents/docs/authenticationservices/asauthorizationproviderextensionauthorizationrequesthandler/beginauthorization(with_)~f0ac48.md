---
title: "beginAuthorization(with:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequesthandler/beginauthorization(with:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequesthandler/beginauthorization(with:)
kind: method
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+"
---

# beginAuthorization(with:)

*Instance Method*

Tells your request handler to authorize the given request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+

```swift
func beginAuthorization(with request: ASAuthorizationProviderExtensionAuthorizationRequest)
```

## Parameters

- `request`: The request to be authorized.

## Discussion

The system calls this method on the main thread.

## See Also

### Starting or Canceling a Request

- [`cancelAuthorization(with:)`](cancelauthorization(with_)~2eae90.md) — Tells your request handler to cancel the authorization of the given request.
- [`ASAuthorizationProviderExtensionAuthorizationRequest`](../asauthorizationproviderextensionauthorizationrequest.md) — An authorization request that your provider extension handles.
