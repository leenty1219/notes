---
title: "kSecCodeInfoTotalSignatures"
path: /documentation/security/kseccodeinfototalsignatures
url: https://developer.apple.com/documentation/security/kseccodeinfototalsignatures
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoTotalSignatures

*Global Variable*

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoTotalSignatures: CFString
```

## Discussion

Key in the dictionary returned by SecCodeCopySigningInformation. The value is a CFNumber giving the total number of signature slots present on the code object (ranging from 1 to kSecCSMaxSignatures).
