---
title: "kSecACLAuthorizationImportWrapped"
path: /documentation/security/ksecaclauthorizationimportwrapped
url: https://developer.apple.com/documentation/security/ksecaclauthorizationimportwrapped
kind: var
module: Security
platforms: "macOS 10.7+"
---

# kSecACLAuthorizationImportWrapped

*Global Variable*

Import an encrypted key. This tag is checked on the key being imported; in addition, the `CSSM_ACL_AUTHORIZATION_DECRYPT` tag is checked for any key used in the unwrapping operation.

**Availability:** macOS 10.7+

```swift
let kSecACLAuthorizationImportWrapped: CFString
```
