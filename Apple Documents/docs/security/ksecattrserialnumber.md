---
title: "kSecAttrSerialNumber"
path: /documentation/security/ksecattrserialnumber
url: https://developer.apple.com/documentation/security/ksecattrserialnumber
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrSerialNumber

*Global Variable*

A key whose value indicates the item’s serial number.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrSerialNumber: CFString
```

## Discussion

The corresponding value is of type [`CFData`](../corefoundation/cfdata.md) and contains the serial number data of a certificate. Items of class [`kSecClassCertificate`](ksecclasscertificate.md) have this attribute. Read only.
