---
title: "kSecAttrIsInvisible"
path: /documentation/security/ksecattrisinvisible
url: https://developer.apple.com/documentation/security/ksecattrisinvisible
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrIsInvisible

*Global Variable*

A key with a value that’s a Boolean indicating the item’s visibility.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrIsInvisible: CFString
```

## Discussion

The corresponding value is of type [`CFBoolean`](../corefoundation/cfboolean.md) and is [`kCFBooleanTrue`](../corefoundation/kcfbooleantrue.md) if the item is invisible (that is, should not be displayed).
