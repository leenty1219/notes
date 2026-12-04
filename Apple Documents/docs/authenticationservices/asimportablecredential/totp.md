---
title: "ASImportableCredential.TOTP"
path: /documentation/authenticationservices/asimportablecredential/totp
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/totp
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredential.TOTP

*Structure*

A type to represent a time-based one-time password generator (TOTP).

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct TOTP
```

## Overview

This type is a representation of `TOTP` as defined in the Credential Exchange Format (CXF) specification.

## Topics

### Accessing TOTP properties

- [`secret`](totp/secret.md) — The secret associated with this generator.
- [`period`](totp/period.md) — The period, in seconds, used by the generator to refresh codes.
- [`digits`](totp/digits.md) — The number of digits in the code used by the generator.
- [`algorithm`](totp/algorithm-swift.property.md) — The algorithm used by the generator.
- [`ASImportableCredential.TOTP.Algorithm`](totp/algorithm-swift.enum.md) — An enumeration of algorithm types that all importers are expected to support.
- [`issuer`](totp/issuer.md) — The issuer of the generator, if any.

### Initializers

- [`init(secret:period:digits:userName:algorithm:issuer:)`](totp/init(secret_period_digits_username_algorithm_issuer_)~a07558.md)

### Instance Properties

- [`userName`](totp/username.md) — The user name associated with the generator. When instantiating from JSON, this property will be populated from the “username” field.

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
- [`ASImportableCredential.Passkey`](passkey.md) — A type to represent a passkey credential.
- [`ASImportableCredential.totp(_:)`](totp(__)~3356ef.md) — A time-based one-time password (TOTP) credential.
