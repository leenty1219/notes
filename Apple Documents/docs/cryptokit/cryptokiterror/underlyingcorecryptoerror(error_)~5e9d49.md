---
title: "CryptoKitError.underlyingCoreCryptoError(error:)"
path: /documentation/cryptokit/cryptokiterror/underlyingcorecryptoerror(error:)
url: https://developer.apple.com/documentation/cryptokit/cryptokiterror/underlyingcorecryptoerror(error:)
kind: case
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CryptoKitError.underlyingCoreCryptoError(error:)

*Case*

The underlying corecrypto library is unable to complete the requested action.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
case underlyingCoreCryptoError(error: Int32)
```

## See Also

### Reporting errors

- [`CryptoKitError.incorrectKeySize`](incorrectkeysize.md) — The key size is incorrect.
- [`CryptoKitError.invalidParameter`](invalidparameter.md) — The parameter is invalid.
- [`CryptoKitError.incorrectParameterSize`](incorrectparametersize.md) — The parameter size is incorrect.
- [`CryptoKitError.authenticationFailure`](authenticationfailure.md) — The authentication tag or signature is incorrect.
- [`CryptoKitError.wrapFailure`](wrapfailure.md) — The framework can’t wrap the specified key.
- [`CryptoKitError.unwrapFailure`](unwrapfailure.md) — The framework can’t unwrap the specified key.
