---
title: "kSecAttrSecurityDomain"
path: /documentation/security/ksecattrsecuritydomain
url: https://developer.apple.com/documentation/security/ksecattrsecuritydomain
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrSecurityDomain

*Global Variable*

A key whose value is a string indicating the item’s security domain.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrSecurityDomain: CFString
```

## Discussion

The corresponding value is of type [`CFString`](../corefoundation/cfstring.md) and represents the Internet security domain. Items of class [`kSecClassInternetPassword`](ksecclassinternetpassword.md) have this attribute.
