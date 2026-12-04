---
title: "ASAuthorizationWebBrowserPlatformPublicKeyCredentialProvider"
path: /documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialprovider-1c8cl
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialprovider-1c8cl
kind: protocol
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.6+, macOS 13.5+"
---

# ASAuthorizationWebBrowserPlatformPublicKeyCredentialProvider

*Protocol*

A protocol for creating passkey requests.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.6+, macOS 13.5+

```occ
@protocol ASAuthorizationWebBrowserPlatformPublicKeyCredentialProvider
```

## Topics

### Creating passkey assertion requests

- [`createCredentialAssertionRequestWithClientData:`](asauthorizationwebbrowserplatformpublickeycredentialprovider-1c8cl/createcredentialassertionrequestwithclientdata_~6691db.md)
- [`createCredentialRegistrationRequestWithClientData:name:userID:`](asauthorizationwebbrowserplatformpublickeycredentialprovider-1c8cl/createcredentialregistrationrequestwithclientdata_name_userid_~bb4ffb.md)

### Instance Methods

- [`createCredentialRegistrationRequestWithClientData:name:userID:requestStyle:`](asauthorizationwebbrowserplatformpublickeycredentialprovider-1c8cl/createcredentialregistrationrequestwithclientdata_name_userid_requeststyle_~606c5a.md)

## Relationships

### Conforming Types

- [`ASAuthorizationPlatformPublicKeyCredentialProvider`](asauthorizationplatformpublickeycredentialprovider.md) — A mechanism for providing public key credential requests to an app or service with iCloud Keychain.
