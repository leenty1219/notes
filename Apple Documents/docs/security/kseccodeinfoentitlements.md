---
title: "kSecCodeInfoEntitlements"
path: /documentation/security/kseccodeinfoentitlements
url: https://developer.apple.com/documentation/security/kseccodeinfoentitlements
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoEntitlements

*Global Variable*

A key whose value represents the embedded entitlement blob of the code, if any.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoEntitlements: CFString
```

## Discussion

The value is a [`CFData`](../corefoundation/cfdata.md) object.

Specify the [`kSecCSRequirementInformation`](kseccsrequirementinformation.md) flag when calling the [`SecCodeCopySigningInformation(_:_:_:)`](seccodecopysigninginformation(______)~ff38b3.md) to get this information.
