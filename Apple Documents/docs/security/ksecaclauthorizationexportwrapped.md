---
title: "kSecACLAuthorizationExportWrapped"
path: /documentation/security/ksecaclauthorizationexportwrapped
url: https://developer.apple.com/documentation/security/ksecaclauthorizationexportwrapped
kind: var
module: Security
platforms: "macOS 10.7+"
---

# kSecACLAuthorizationExportWrapped

*Global Variable*

Export a wrapped (that is, encrypted) key. This tag is checked on the key being exported; in addition, the `CSSM_ACL_AUTHORIZATION_ENCRYPT` tag is checked for any key used in the wrapping operation.

**Availability:** macOS 10.7+

```swift
let kSecACLAuthorizationExportWrapped: CFString
```
