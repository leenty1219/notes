---
title: "kSecAttrModificationDate"
path: /documentation/security/ksecattrmodificationdate
url: https://developer.apple.com/documentation/security/ksecattrmodificationdate
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrModificationDate

*Global Variable*

A key with a value that indicates the item’s most recent modification date.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrModificationDate: CFString
```

## Discussion

The corresponding value is of type [`CFDate`](../corefoundation/cfdate.md) and represents the last time the item was updated. Read only.
