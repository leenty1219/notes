---
title: "kSecAttrCreationDate"
path: /documentation/security/ksecattrcreationdate
url: https://developer.apple.com/documentation/security/ksecattrcreationdate
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrCreationDate

*Global Variable*

A key with a value that indicates the item’s creation date.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrCreationDate: CFString
```

## Discussion

The corresponding value is of type [`CFDate`](../corefoundation/cfdate.md) and represents the date the item was created. Read only.
