---
title: "ASAuthorizationWebBrowserExternallyAuthenticatableRequest"
path: /documentation/authenticationservices/asauthorizationwebbrowserexternallyauthenticatablerequest
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserexternallyauthenticatablerequest
kind: protocol
module: Authentication Services
platforms: "macOS 13.3+"
---

# ASAuthorizationWebBrowserExternallyAuthenticatableRequest

*Protocol*

An authorization request for which a web browser can retrieve credentials.

**Availability:** macOS 13.3+

```swift
protocol ASAuthorizationWebBrowserExternallyAuthenticatableRequest : NSObjectProtocol
```

## Topics

### Local authentication

- [`authenticatedContext`](asauthorizationwebbrowserexternallyauthenticatablerequest/authenticatedcontext.md) — The local authentication context for the authorization.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Conforming Types

- [`ASAuthorizationPlatformPublicKeyCredentialAssertionRequest`](asauthorizationplatformpublickeycredentialassertionrequest.md) — The concrete assertion request type for platform credentials.

## See Also

### Website authentication requests

- [`ASAuthorizationWebBrowserPlatformPublicKeyCredentialAssertionRequest`](asauthorizationwebbrowserplatformpublickeycredentialassertionrequest.md) — An interface you use to respond to authentication challenges in a web browser.
- [`ASAuthorizationWebBrowserPlatformPublicKeyCredentialRegistrationRequest`](asauthorizationwebbrowserplatformpublickeycredentialregistrationrequest.md) — An interface you use to respond to passkey-creation challenges in a web browser.
