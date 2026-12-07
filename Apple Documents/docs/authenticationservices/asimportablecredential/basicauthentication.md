---
title: "ASImportableCredential.BasicAuthentication"
path: /documentation/authenticationservices/asimportablecredential/basicauthentication
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/basicauthentication
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredential.BasicAuthentication

*Structure*

A type to represent a basic authentication password.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct BasicAuthentication
```

## Overview

This type is a representation of `BasicAuth` as defined in the Credential Exchange Format (CXF) specification.

## Topics

### Accessing authentication properties

- [`password`](basicauthentication/password.md) — The password associated with the credential.
- [`ASImportableEditableField`](../asimportableeditablefield.md) — A field that someone can edit within a credential.

### Initializers

- [`init(userName:password:)`](basicauthentication/init(username_password_)~641eeb.md)

### Instance Properties

- [`userName`](basicauthentication/username.md) — The user name associated with this credential. When instantiating from JSON, this property will be populated from the “username” field.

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
- [`ASImportableCredential.passkey(_:)`](passkey(__)~b439e3.md) — A passkey credential.
- [`ASImportableCredential.Passkey`](passkey.md) — A type to represent a passkey credential.
- [`ASImportableCredential.totp(_:)`](totp(__)~3356ef.md) — A time-based one-time password (TOTP) credential.
- [`ASImportableCredential.TOTP`](totp.md) — A type to represent a time-based one-time password generator (TOTP).
