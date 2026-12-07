---
title: "ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialRegistrationRequest"
path: /documentation/authenticationservices/asauthorizationwebbrowsersecuritykeypublickeycredentialregistrationrequest
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowsersecuritykeypublickeycredentialregistrationrequest
kind: protocol
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+"
---

# ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialRegistrationRequest

*Protocol*

An interface you use to respond to password-creation challenges in a web browser.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+

```swift
protocol ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialRegistrationRequest
```

## Topics

### Information about the registration

- [`clientData`](asauthorizationwebbrowsersecuritykeypublickeycredentialregistrationrequest/clientdata-3hz81.md) — The client data to supply to the relying party.

## Relationships

### Conforming Types

- [`ASAuthorizationSecurityKeyPublicKeyCredentialRegistrationRequest`](asauthorizationsecuritykeypublickeycredentialregistrationrequest.md) — The object for registering a new security key credential.

## See Also

### Website authentication requests

- [`ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialAssertionRequest`](asauthorizationwebbrowsersecuritykeypublickeycredentialassertionrequest.md) — An interface you use to respond to authentication challenges in a web browser.
