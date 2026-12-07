---
title: "kSecCodeInfoChangedFiles"
path: /documentation/security/kseccodeinfochangedfiles
url: https://developer.apple.com/documentation/security/kseccodeinfochangedfiles
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoChangedFiles

*Global Variable*

A key whose value is a list of all files in the code that may have been modified by the process of signing it.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoChangedFiles: CFString
```

## Discussion

The value is a [`CFArray`](../corefoundation/cfarray.md) array of [`CFURL`](../corefoundation/cfurl.md) objects. Files not in this list have not been touched by the signing operation.

Specify the [`kSecCSContentInformation`](kseccscontentinformation.md) flag when calling the [`SecCodeCopySigningInformation(_:_:_:)`](seccodecopysigninginformation(______)~ff38b3.md) function to get this information.
