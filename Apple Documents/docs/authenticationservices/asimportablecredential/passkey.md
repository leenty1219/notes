---
title: "ASImportableCredential.Passkey"
path: /documentation/authenticationservices/asimportablecredential/passkey
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/passkey
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredential.Passkey

*Structure*

A type to represent a passkey credential.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct Passkey
```

## Overview

This type is a representation of `Passkey` as defined in the Credential Exchange Format (CXF) specification.

## Topics

### Creating a passkey instance

- [`init(credentialID:relyingPartyIdentifier:userName:userDisplayName:userHandle:key:)`](passkey/init(credentialid_relyingpartyidentifier_username_userdisplayname_userhandle_key_)~f48ec7.md) — Creates a passkey instance.

### Accessing passkey properties

- [`credentialID`](passkey/credentialid.md) — The credential ID associated with this passkey.
- [`relyingPartyIdentifier`](passkey/relyingpartyidentifier.md) — The relying party identifier associated with the passkey.
- [`userName`](passkey/username.md) — The username associated with the passkey.
- [`userDisplayName`](passkey/userdisplayname.md) — The human-readable name associated with the passkey.
- [`userHandle`](passkey/userhandle.md) — The user handle associated with the passkey.
- [`key`](passkey/key.md) — The private key associated with this passkey.

### Initializers

- [`init(credentialID:relyingPartyIdentifier:userName:userDisplayName:userHandle:key:fido2Extensions:)`](passkey/init(credentialid_relyingpartyidentifier_username_userdisplayname_userhandle_key_fido2extensions_)~34d8d7.md)

### Instance Properties

- [`fido2Extensions`](passkey/fido2extensions.md) — The FIDO2 extensions associated with this passkey.

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Login credential types

- [`ASImportableCredential.basicAuthentication(_:)`](basicauthentication(__)~2640f8.md) — A password credential.
- [`ASImportableCredential.BasicAuthentication`](basicauthentication.md) — A type to represent a basic authentication password.
- [`ASImportableCredential.passkey(_:)`](passkey(__)~b439e3.md) — A passkey credential.
- [`ASImportableCredential.totp(_:)`](totp(__)~3356ef.md) — A time-based one-time password (TOTP) credential.
- [`ASImportableCredential.TOTP`](totp.md) — A type to represent a time-based one-time password generator (TOTP).
