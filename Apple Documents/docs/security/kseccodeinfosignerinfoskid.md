---
title: "kSecCodeInfoSignerInfoSKID"
path: /documentation/security/kseccodeinfosignerinfoskid
url: https://developer.apple.com/documentation/security/kseccodeinfosignerinfoskid
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoSignerInfoSKID

*Global Variable*

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoSignerInfoSKID: CFString
```

## Discussion

Key in the dictionary returned by SecCodeCopySigningInformation. The value is a CFData containing the Subject Key Identifier (SKID) of the leaf signing certificate. Useful for looking up detached certificates.
