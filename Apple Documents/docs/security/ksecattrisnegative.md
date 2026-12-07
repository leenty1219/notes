---
title: "kSecAttrIsNegative"
path: /documentation/security/ksecattrisnegative
url: https://developer.apple.com/documentation/security/ksecattrisnegative
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrIsNegative

*Global Variable*

A key with a value that’s a Boolean indicating whether the item has a valid password.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrIsNegative: CFString
```

## Discussion

The corresponding value is of type [`CFBoolean`](../corefoundation/cfboolean.md) and indicates whether there is a valid password associated with this keychain item. This is useful if your application doesn’t want a password for some particular service to be stored in the keychain, but prefers that it always be entered by the user.
