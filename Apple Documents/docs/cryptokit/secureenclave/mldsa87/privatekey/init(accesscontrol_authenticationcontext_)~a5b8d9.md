---
title: "init(accessControl:authenticationContext:)"
path: /documentation/cryptokit/secureenclave/mldsa87/privatekey/init(accesscontrol:authenticationcontext:)
url: https://developer.apple.com/documentation/cryptokit/secureenclave/mldsa87/privatekey/init(accesscontrol:authenticationcontext:)
kind: init
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(accessControl:authenticationContext:)

*Initializer*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(accessControl: SecAccessControl = SecAccessControlCreateWithFlags(nil, kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly, [], nil)!, authenticationContext: LAContext? = nil) throws
```
