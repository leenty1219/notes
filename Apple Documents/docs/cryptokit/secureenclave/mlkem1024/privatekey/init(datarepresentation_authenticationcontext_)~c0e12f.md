---
title: "init(dataRepresentation:authenticationContext:)"
path: /documentation/cryptokit/secureenclave/mlkem1024/privatekey/init(datarepresentation:authenticationcontext:)
url: https://developer.apple.com/documentation/cryptokit/secureenclave/mlkem1024/privatekey/init(datarepresentation:authenticationcontext:)
kind: init
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(dataRepresentation:authenticationContext:)

*Initializer*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init<D>(dataRepresentation: D, authenticationContext: LAContext? = nil) throws where D : DataProtocol
```

## See Also

### Creating a private key

- [`generate()`](generate().md) — Generates a new random private key.
- [`init(accessControl:authenticationContext:)`](init(accesscontrol_authenticationcontext_)~a5b8d9.md)
