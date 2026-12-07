---
title: "kSecCodeInfoRequirementData"
path: /documentation/security/kseccodeinforequirementdata
url: https://developer.apple.com/documentation/security/kseccodeinforequirementdata
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoRequirementData

*Global Variable*

A key whose value is the internal requirements of the code as a binary blob.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoRequirementData: CFString
```

## Discussion

The value is a [`CFData`](../corefoundation/cfdata.md) object. If there is an explicit designated requirement, then it’s included in this data blob.

Specify the [`kSecCSRequirementInformation`](kseccsrequirementinformation.md) flag when calling the [`SecCodeCopySigningInformation(_:_:_:)`](seccodecopysigninginformation(______)~ff38b3.md) function to get this information.
