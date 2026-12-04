---
title: "kSecCodeInfoSource"
path: /documentation/security/kseccodeinfosource
url: https://developer.apple.com/documentation/security/kseccodeinfosource
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoSource

*Global Variable*

The source of the code signature used for the code object in a format suitable for display.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoSource: CFString
```

## Discussion

The value is a [`CFString`](../corefoundation/cfstring.md) object. This string is for display purposes only. Don’t rely on the precise value returned.

This is generic information returned regardless of which [Code Signing Information Flags](code-signing-information-flags.md) you pass to the [`SecCodeCopySigningInformation(_:_:_:)`](seccodecopysigninginformation(______)~ff38b3.md) function.
