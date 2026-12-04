---
title: "generate()"
path: /documentation/cryptokit/secureenclave/mlkem1024/privatekey/generate()
url: https://developer.apple.com/documentation/cryptokit/secureenclave/mlkem1024/privatekey/generate()
kind: method
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# generate()

*Type Method*

Generates a new random private key.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static func generate() throws -> SecureEnclave.MLKEM1024.PrivateKey
```

## Return Value

The generated private key

## Discussion

This method implements the required interface for the KEMPrivateKey extension, in this case invoking the initializer with a default SecAccessControl and no LAContext.

## See Also

### Creating a private key

- [`init(accessControl:authenticationContext:)`](init(accesscontrol_authenticationcontext_)~a5b8d9.md)
- [`init(dataRepresentation:authenticationContext:)`](init(datarepresentation_authenticationcontext_)~c0e12f.md)
