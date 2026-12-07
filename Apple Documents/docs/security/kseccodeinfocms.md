---
title: "kSecCodeInfoCMS"
path: /documentation/security/kseccodeinfocms
url: https://developer.apple.com/documentation/security/kseccodeinfocms
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoCMS

*Global Variable*

A key whose value is the CMS cryptographic object that secures the code signature.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoCMS: CFString
```

## Discussion

The value is a [`CFData`](../corefoundation/cfdata.md) object. Empty for ad-hoc signed code.

Specify the [`kSecCSSigningInformation`](kseccssigninginformation.md) flag when calling the [`SecCodeCopySigningInformation(_:_:_:)`](seccodecopysigninginformation(______)~ff38b3.md) function to get this information.
