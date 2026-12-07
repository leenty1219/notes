---
title: "ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialAssertionRequest"
path: /documentation/authenticationservices/asauthorizationwebbrowsersecuritykeypublickeycredentialassertionrequest
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowsersecuritykeypublickeycredentialassertionrequest
kind: protocol
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+"
---

# ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialAssertionRequest

*Protocol*

An interface you use to respond to authentication challenges in a web browser.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+

```swift
protocol ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialAssertionRequest
```

## Topics

### Information about the assertion

- [`clientData`](asauthorizationwebbrowsersecuritykeypublickeycredentialassertionrequest/clientdata-1ld1w.md) — The client data to supply to the relying party.

## Relationships

### Conforming Types

- [`ASAuthorizationSecurityKeyPublicKeyCredentialAssertionRequest`](asauthorizationsecuritykeypublickeycredentialassertionrequest.md) — A class that defines the assertion request type for security key credentials.

## See Also

### Website authentication requests

- [`ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialRegistrationRequest`](asauthorizationwebbrowsersecuritykeypublickeycredentialregistrationrequest.md) — An interface you use to respond to password-creation challenges in a web browser.
