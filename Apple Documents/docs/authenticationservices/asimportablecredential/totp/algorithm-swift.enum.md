---
title: "ASImportableCredential.TOTP.Algorithm"
path: /documentation/authenticationservices/asimportablecredential/totp/algorithm-swift.enum
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/totp/algorithm-swift.enum
kind: enum
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredential.TOTP.Algorithm

*Enumeration*

An enumeration of algorithm types that all importers are expected to support.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
enum Algorithm
```

## Topics

### Algorithms

- [`ASImportableCredential.TOTP.Algorithm.sha1`](algorithm-swift.enum/sha1.md) — The SHA-1 algorithm.
- [`ASImportableCredential.TOTP.Algorithm.sha256`](algorithm-swift.enum/sha256.md) — The SHA-256 algorithm.
- [`ASImportableCredential.TOTP.Algorithm.sha512`](algorithm-swift.enum/sha512.md) — The SHA-512 algorithm.

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing TOTP properties

- [`secret`](secret.md) — The secret associated with this generator.
- [`period`](period.md) — The period, in seconds, used by the generator to refresh codes.
- [`digits`](digits.md) — The number of digits in the code used by the generator.
- [`algorithm`](algorithm-swift.property.md) — The algorithm used by the generator.
- [`issuer`](issuer.md) — The issuer of the generator, if any.
