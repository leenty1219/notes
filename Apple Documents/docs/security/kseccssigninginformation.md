---
title: "kSecCSSigningInformation"
path: /documentation/security/kseccssigninginformation
url: https://developer.apple.com/documentation/security/kseccssigninginformation
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCSSigningInformation

*Global Variable*

Cryptographic signing information.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var kSecCSSigningInformation: UInt32 { get }
```

## Discussion

The certificate chain and Cryptographic Message Syntax (CMS) data (if any). For ad-hoc signed code, there are no certificates and the CMS data is empty.
