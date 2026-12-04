---
title: "kSecAttrCertificateEncoding"
path: /documentation/security/ksecattrcertificateencoding
url: https://developer.apple.com/documentation/security/ksecattrcertificateencoding
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrCertificateEncoding

*Global Variable*

A key whose value indicates the item’s certificate encoding.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrCertificateEncoding: CFString
```

## Discussion

The corresponding value is of type [`CFNumber`](../corefoundation/cfnumber.md) and denotes the certificate encoding (see the `CSSM_CERT_ENCODING` enumeration in cssmtype.h). Items of class [`kSecClassCertificate`](ksecclasscertificate.md) have this attribute. Read only.
