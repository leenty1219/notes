---
title: "ASAuthorizationWebBrowserPlatformPublicKeyCredential"
path: /documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredential-swift.struct
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredential-swift.struct
kind: struct
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.4+, macOS 13.3+"
---

# ASAuthorizationWebBrowserPlatformPublicKeyCredential

*Structure*

A structure that describes a passkey stored in the keychain, or managed by a third-party credential manager.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.4+, macOS 13.3+

```swift
struct ASAuthorizationWebBrowserPlatformPublicKeyCredential
```

## Overview

Use [`ASAuthorizationWebBrowserPlatformPublicKeyCredential`](asauthorizationwebbrowserplatformpublickeycredential-swift.struct.md) to describe passkeys in your browser app’s user interface so the person can choose a passkey. Get the chosen passkey’s [`credentialID`](asauthorizationwebbrowserplatformpublickeycredential-swift.struct/credentialid.md) to create a [`ASAuthorizationPlatformPublicKeyCredentialDescriptor`](asauthorizationplatformpublickeycredentialdescriptor.md) that identifies the passkey to the operating system.

## Topics

### Describing credentials

- [`customTitle`](asauthorizationwebbrowserplatformpublickeycredential-swift.struct/customtitle.md) — A string the person can supply to describe this credential.
- [`name`](asauthorizationwebbrowserplatformpublickeycredential-swift.struct/name.md) — The user name for the account associated with this credential.
- [`providerName`](asauthorizationwebbrowserplatformpublickeycredential-swift.struct/providername.md) — The name of the app that manages this credential, or “iCloud Keychain” if it’s the operating system.
- [`relyingParty`](asauthorizationwebbrowserplatformpublickeycredential-swift.struct/relyingparty.md) — The relying party that issues challenges for this credential.
- [`userHandle`](asauthorizationwebbrowserplatformpublickeycredential-swift.struct/userhandle.md) — A unique identifier for the user account at the relying party.

### Identifying credentials

- [`credentialID`](asauthorizationwebbrowserplatformpublickeycredential-swift.struct/credentialid.md) — The identifier the operating system uses for this credential.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using passkeys

- [`platformCredentials(forRelyingParty:)`](asauthorizationwebbrowserpublickeycredentialmanager/platformcredentials(forrelyingparty_)~f42f6d.md) — Gets a list of passkeys available for authenticating with the given relying party.
