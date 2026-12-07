---
title: "kSecCodeInfoChosenSignature"
path: /documentation/security/kseccodeinfochosensignature
url: https://developer.apple.com/documentation/security/kseccodeinfochosensignature
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoChosenSignature

*Global Variable*

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoChosenSignature: CFString
```

## Discussion

Key in the dictionary returned by SecCodeCopySigningInformation. The value is a CFNumber containing the 1-based index of the signature slot that was selected for validation and information retrieval.
