---
title: "ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialProvider"
path: /documentation/authenticationservices/asauthorizationwebbrowsersecuritykeypublickeycredentialprovider-8xc1s
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowsersecuritykeypublickeycredentialprovider-8xc1s
kind: protocol
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+"
---

# ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialProvider

*Protocol*

A protocol for creating passkey requests.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+

```swift
protocol ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialProvider
```

## Topics

### Creating credential assertion requests

- [`createCredentialAssertionRequest(clientData:)`](asauthorizationwebbrowsersecuritykeypublickeycredentialprovider-8xc1s/createcredentialassertionrequest(clientdata_)~2b06e3.md) — Creates a credential assertion request for authenticating to the relying party.
- [`createCredentialRegistrationRequest(clientData:displayName:name:userID:)`](asauthorizationwebbrowsersecuritykeypublickeycredentialprovider-8xc1s/createcredentialregistrationrequest(clientdata_displayname_name_userid_)~73d896.md) — Creates a credential registration request for registering a new password with the relying party.

## Relationships

### Conforming Types

- [`ASAuthorizationSecurityKeyPublicKeyCredentialProvider`](asauthorizationsecuritykeypublickeycredentialprovider.md) — A mechanism for providing public key credential requests to an app or service with a physical security key.
