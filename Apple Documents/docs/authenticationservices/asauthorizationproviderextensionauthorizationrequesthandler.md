---
title: "ASAuthorizationProviderExtensionAuthorizationRequestHandler"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequesthandler
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequesthandler
kind: protocol
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+"
---

# ASAuthorizationProviderExtensionAuthorizationRequestHandler

*Protocol*

An interface through which a single sign-on (SSO) authentication provider extension handles authentication requests.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+

```swift
@MainActor protocol ASAuthorizationProviderExtensionAuthorizationRequestHandler : NSObjectProtocol
```

## Topics

### Starting or Canceling a Request

- [`beginAuthorization(with:)`](asauthorizationproviderextensionauthorizationrequesthandler/beginauthorization(with_)~f0ac48.md) — Tells your request handler to authorize the given request.
- [`cancelAuthorization(with:)`](asauthorizationproviderextensionauthorizationrequesthandler/cancelauthorization(with_)~2eae90.md) — Tells your request handler to cancel the authorization of the given request.
- [`ASAuthorizationProviderExtensionAuthorizationRequest`](asauthorizationproviderextensionauthorizationrequest.md) — An authorization request that your provider extension handles.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Performing enterprise single sign-on

- [`ASAuthorizationSingleSignOnProvider`](asauthorizationsinglesignonprovider.md) — A mechanism for generating requests to authenticate users with third-party providers.
- [`ASAuthorizationSingleSignOnCredential`](asauthorizationsinglesignoncredential.md) — A credential that results from a successful single sign-on (SSO) authentication.
- [`ASAuthorizationProviderExtensionAuthorizationResult`](asauthorizationproviderextensionauthorizationresult.md) — The result of an authorization request.
- [`ASAuthorizationController.RequestOptions`](asauthorizationcontroller/requestoptions.md) — Options that modify how a controller performs authorization requests.
