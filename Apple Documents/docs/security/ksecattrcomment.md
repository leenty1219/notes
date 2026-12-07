---
title: "kSecAttrComment"
path: /documentation/security/ksecattrcomment
url: https://developer.apple.com/documentation/security/ksecattrcomment
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrComment

*Global Variable*

A key with a value that’s a string indicating a comment associated with the item.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrComment: CFString
```

## Discussion

The corresponding value is of type [`CFString`](../corefoundation/cfstring.md) and contains the user-editable comment for this item.
