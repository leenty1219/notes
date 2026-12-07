---
title: "init(dataRepresentation:authenticationContext:)"
path: /documentation/cryptokit/secureenclave/p256/keyagreement/privatekey/init(datarepresentation:authenticationcontext:)
url: https://developer.apple.com/documentation/cryptokit/secureenclave/p256/keyagreement/privatekey/init(datarepresentation:authenticationcontext:)
kind: init
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 9.0+"
---

# init(dataRepresentation:authenticationContext:)

*Initializer*

Creates a P-256 private key for key agreement from a data representation of the key with the given authentication context.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 9.0+

```swift
init(dataRepresentation: Data, authenticationContext: LAContext? = nil) throws
```

## Parameters

- `dataRepresentation`: A data representation of the key.
- `authenticationContext`: A local authentication context.

## See Also

### Creating a private key

- [`init(compactRepresentable:accessControl:authenticationContext:)`](init(compactrepresentable_accesscontrol_authenticationcontext_)~96e230.md) — Creates a P-256 private key for key agreement with the specified access control.
