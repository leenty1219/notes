---
title: "CryptoKitError"
path: /documentation/cryptokit/cryptokiterror
url: https://developer.apple.com/documentation/cryptokit/cryptokiterror
kind: enum
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CryptoKitError

*Enumeration*

General cryptography errors used by CryptoKit.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum CryptoKitError
```

## Topics

### Reporting errors

- [`CryptoKitError.incorrectKeySize`](cryptokiterror/incorrectkeysize.md) — The key size is incorrect.
- [`CryptoKitError.invalidParameter`](cryptokiterror/invalidparameter.md) — The parameter is invalid.
- [`CryptoKitError.incorrectParameterSize`](cryptokiterror/incorrectparametersize.md) — The parameter size is incorrect.
- [`CryptoKitError.underlyingCoreCryptoError(error:)`](cryptokiterror/underlyingcorecryptoerror(error_)~5e9d49.md) — The underlying corecrypto library is unable to complete the requested action.
- [`CryptoKitError.authenticationFailure`](cryptokiterror/authenticationfailure.md) — The authentication tag or signature is incorrect.
- [`CryptoKitError.wrapFailure`](cryptokiterror/wrapfailure.md) — The framework can’t wrap the specified key.
- [`CryptoKitError.unwrapFailure`](cryptokiterror/unwrapfailure.md) — The framework can’t unwrap the specified key.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`CryptoKitASN1Error`](cryptokitasn1error.md) — Errors from decoding ASN.1 content.
