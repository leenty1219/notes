---
title: "kSecCodeInfoRequirements"
path: /documentation/security/kseccodeinforequirements
url: https://developer.apple.com/documentation/security/kseccodeinforequirements
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoRequirements

*Global Variable*

A key whose value is the internal requirements of the code as a text string in canonical syntax.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoRequirements: CFString
```

## Discussion

The value is a [`CFString`](../corefoundation/cfstring.md) object. If there is an explicit designated requirement, then it’s included in this text string.

Specify the [`kSecCSRequirementInformation`](kseccsrequirementinformation.md) flag when calling the [`SecCodeCopySigningInformation(_:_:_:)`](seccodecopysigninginformation(______)~ff38b3.md) function to get this information.
