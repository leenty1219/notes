---
title: "CryptoKitError.wrapFailure"
path: /documentation/cryptokit/cryptokiterror/wrapfailure
url: https://developer.apple.com/documentation/cryptokit/cryptokiterror/wrapfailure
kind: case
module: Apple CryptoKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# CryptoKitError.wrapFailure

*Case*

The framework can’t wrap the specified key.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
case wrapFailure
```

## See Also

### Reporting errors

- [`CryptoKitError.incorrectKeySize`](incorrectkeysize.md) — The key size is incorrect.
- [`CryptoKitError.invalidParameter`](invalidparameter.md) — The parameter is invalid.
- [`CryptoKitError.incorrectParameterSize`](incorrectparametersize.md) — The parameter size is incorrect.
- [`CryptoKitError.underlyingCoreCryptoError(error:)`](underlyingcorecryptoerror(error_)~5e9d49.md) — The underlying corecrypto library is unable to complete the requested action.
- [`CryptoKitError.authenticationFailure`](authenticationfailure.md) — The authentication tag or signature is incorrect.
- [`CryptoKitError.unwrapFailure`](unwrapfailure.md) — The framework can’t unwrap the specified key.
