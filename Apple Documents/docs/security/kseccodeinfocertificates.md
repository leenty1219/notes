---
title: "kSecCodeInfoCertificates"
path: /documentation/security/kseccodeinfocertificates
url: https://developer.apple.com/documentation/security/kseccodeinfocertificates
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoCertificates

*Global Variable*

A key whose value is an array of certificates representing the certificate chain of the signing certificate as seen by the system.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoCertificates: CFString
```

## Discussion

The value is a [`CFArray`](../corefoundation/cfarray.md) array of [`SecCertificate`](seccertificate.md) objects that the system uses to process the signature. Absent for ad-hoc signed code. May be partial or absent in the case of error.

Specify the [`kSecCSSigningInformation`](kseccssigninginformation.md) flag when calling the [`SecCodeCopySigningInformation(_:_:_:)`](seccodecopysigninginformation(______)~ff38b3.md) function to get this information.
