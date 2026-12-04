---
title: "ASAuthorizationWebBrowserPlatformPublicKeyCredentialAssertionRequest"
path: /documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialassertionrequest
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialassertionrequest
kind: protocol
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.6+, macOS 13.5+"
---

# ASAuthorizationWebBrowserPlatformPublicKeyCredentialAssertionRequest

*Protocol*

An interface you use to respond to authentication challenges in a web browser.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.6+, macOS 13.5+

```swift
protocol ASAuthorizationWebBrowserPlatformPublicKeyCredentialAssertionRequest
```

## Topics

### Information about the assertion

- [`clientData`](asauthorizationwebbrowserplatformpublickeycredentialassertionrequest/clientdata-655pi.md) — The client data to supply to the relying party.
- [`shouldShowHybridTransport`](asauthorizationwebbrowserplatformpublickeycredentialassertionrequest/shouldshowhybridtransport.md) — Whether a remote authenticator that communicates with the operating system using Bluetooth can resolve the challenge.

## Relationships

### Conforming Types

- [`ASAuthorizationPlatformPublicKeyCredentialAssertionRequest`](asauthorizationplatformpublickeycredentialassertionrequest.md) — The concrete assertion request type for platform credentials.

## See Also

### Website authentication requests

- [`ASAuthorizationWebBrowserExternallyAuthenticatableRequest`](asauthorizationwebbrowserexternallyauthenticatablerequest.md) — An authorization request for which a web browser can retrieve credentials.
- [`ASAuthorizationWebBrowserPlatformPublicKeyCredentialRegistrationRequest`](asauthorizationwebbrowserplatformpublickeycredentialregistrationrequest.md) — An interface you use to respond to passkey-creation challenges in a web browser.
