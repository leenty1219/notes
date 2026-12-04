---
title: "kSecCodeInfoIdentifier"
path: /documentation/security/kseccodeinfoidentifier
url: https://developer.apple.com/documentation/security/kseccodeinfoidentifier
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoIdentifier

*Global Variable*

A key whose value is the signing identifier sealed into the signature.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoIdentifier: CFString
```

## Discussion

The value is a [`CFString`](../corefoundation/cfstring.md) object. Absent for unsigned code.

This is generic information returned regardless of which [Code Signing Information Flags](code-signing-information-flags.md) you pass to the [`SecCodeCopySigningInformation(_:_:_:)`](seccodecopysigninginformation(______)~ff38b3.md) function.
