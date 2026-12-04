---
title: "init(compactRepresentable:accessControl:)"
path: /documentation/cryptokit/secureenclave/p256/keyagreement/privatekey/init(compactrepresentable:accesscontrol:)
url: https://developer.apple.com/documentation/cryptokit/secureenclave/p256/keyagreement/privatekey/init(compactrepresentable:accesscontrol:)
kind: init
module: Apple CryptoKit
platforms: "tvOS 13.0+, watchOS 6.0+"
---

# init(compactRepresentable:accessControl:)

*Initializer*

Creates a P-256 private key for key agreement with the specified access control.

**Availability:** tvOS 13.0+, watchOS 6.0+

```swift
init(compactRepresentable: Bool = true, accessControl: SecAccessControl = SecAccessControlCreateWithFlags(nil, kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly, [], nil)!) throws
```

## Parameters

- `compactRepresentable`: A Boolean value that indicates whether CryptoKit creates the key with the structure to enable compact point encoding.
- `accessControl`: The protection type and flags to use when creating the associated access control object.
