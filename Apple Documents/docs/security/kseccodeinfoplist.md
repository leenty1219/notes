---
title: "kSecCodeInfoPList"
path: /documentation/security/kseccodeinfoplist
url: https://developer.apple.com/documentation/security/kseccodeinfoplist
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoPList

*Global Variable*

A key whose value is an information dictionary containing the contents of the secured `Info.plist` file as seen by Code Signing Services.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoPList: CFString
```

## Discussion

The value is a [`CFDictionary`](../corefoundation/cfdictionary.md) object. Absent if no information property list (`Info.plist`) file is known to Code Signing Services. Note that this is not necessarily the same dictionary as the one that would be returned by a [`CFBundle`](../corefoundation/cfbundle.md) function such as [`CFBundleCopyInfoDictionaryForURL(_:)`](../corefoundation/cfbundlecopyinfodictionaryforurl(__)~756151.md), because [`CFBundle`](../corefoundation/cfbundle.md) is free to add entries to the information property list).

This is generic information returned regardless of which [Code Signing Information Flags](code-signing-information-flags.md) you pass to the [`SecCodeCopySigningInformation(_:_:_:)`](seccodecopysigninginformation(______)~ff38b3.md) function.
