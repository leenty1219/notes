---
title: "kSecAttrDescription"
path: /documentation/security/ksecattrdescription
url: https://developer.apple.com/documentation/security/ksecattrdescription
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrDescription

*Global Variable*

A key with a value that’s a string indicating the item’s description.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrDescription: CFString
```

## Discussion

The corresponding value is of type [`CFString`](../corefoundation/cfstring.md) and specifies a user-visible string describing this kind of item (for example, “Disk image password”).
