---
title: "errSSLDecryptionFail"
path: /documentation/security/errssldecryptionfail
url: https://developer.apple.com/documentation/security/errssldecryptionfail
kind: var
module: Security
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# errSSLDecryptionFail

*Global Variable*

Decryption failed.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var errSSLDecryptionFail: OSStatus { get }
```

## Discussion

Among other causes, this may be caused by invalid data coming from the remote host, a damaged crypto key, or insufficient permission to use a key that is stored in the keychain.
