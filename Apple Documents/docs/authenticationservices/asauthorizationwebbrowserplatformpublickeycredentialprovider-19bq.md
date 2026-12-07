---
title: "ASAuthorizationWebBrowserPlatformPublicKeyCredentialProvider"
path: /documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialprovider-19bq
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialprovider-19bq
kind: protocol
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.6+, macOS 13.5+"
---

# ASAuthorizationWebBrowserPlatformPublicKeyCredentialProvider

*Protocol*

A mechanism you use to provide public key credential requests to a browser app.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.6+, macOS 13.5+

```swift
protocol ASAuthorizationWebBrowserPlatformPublicKeyCredentialProvider
```

## Topics

### Creating requests

- [`createCredentialAssertionRequest(clientData:)`](asauthorizationwebbrowserplatformpublickeycredentialprovider-19bq/createcredentialassertionrequest(clientdata_)~2b06e3.md) — Create a credential assertion request, for authenticating to the relying party.
- [`createCredentialRegistrationRequest(clientData:name:userID:)`](asauthorizationwebbrowserplatformpublickeycredentialprovider-19bq/createcredentialregistrationrequest(clientdata_name_userid_)~7edd54.md) — Create a credential registration request, for registering a new passkey with the relying party.
- [`createCredentialRegistrationRequest(clientData:name:userID:requestStyle:)`](asauthorizationwebbrowserplatformpublickeycredentialprovider-19bq/createcredentialregistrationrequest(clientdata_name_userid_requeststyle_)~21b0bf.md)

## Relationships

### Conforming Types

- [`ASAuthorizationPlatformPublicKeyCredentialProvider`](asauthorizationplatformpublickeycredentialprovider.md) — A mechanism for providing public key credential requests to an app or service with iCloud Keychain.
