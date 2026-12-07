---
title: "kSecCodeInfoFormat"
path: /documentation/security/kseccodeinfoformat
url: https://developer.apple.com/documentation/security/kseccodeinfoformat
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoFormat

*Global Variable*

A key whose value is a string representing the type and format of the code in a form suitable for display to a knowledgeable user.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoFormat: CFString
```

## Discussion

The value is a [`CFString`](../corefoundation/cfstring.md) object.

This is generic information returned regardless of which [Code Signing Information Flags](code-signing-information-flags.md)  you pass to the [`SecCodeCopySigningInformation(_:_:_:)`](seccodecopysigninginformation(______)~ff38b3.md) function.
