---
title: "ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialProvider"
path: /documentation/authenticationservices/asauthorizationwebbrowsersecuritykeypublickeycredentialprovider-4gzot
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowsersecuritykeypublickeycredentialprovider-4gzot
kind: protocol
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+"
---

# ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialProvider

*Protocol*

A protocol for creating security key requests.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+

```occ
@protocol ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialProvider
```

## Topics

### Creating credential assertion requests

- [`createCredentialAssertionRequestWithClientData:`](asauthorizationwebbrowsersecuritykeypublickeycredentialprovider-4gzot/createcredentialassertionrequestwithclientdata_~6691db.md) — Creates a credential assertion request for authenticating to the relying party.
- [`createCredentialRegistrationRequestWithClientData:displayName:name:userID:`](asauthorizationwebbrowsersecuritykeypublickeycredentialprovider-4gzot/createcredentialregistrationrequestwithclientdata_displayname_name_userid_~3238d4.md) — Creates a credential registration request for registering a new password with the relying party.

## Relationships

### Conforming Types

- [`ASAuthorizationSecurityKeyPublicKeyCredentialProvider`](asauthorizationsecuritykeypublickeycredentialprovider.md) — A mechanism for providing public key credential requests to an app or service with a physical security key.
