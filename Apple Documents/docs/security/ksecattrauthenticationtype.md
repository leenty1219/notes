---
title: "kSecAttrAuthenticationType"
path: /documentation/security/ksecattrauthenticationtype
url: https://developer.apple.com/documentation/security/ksecattrauthenticationtype
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrAuthenticationType

*Global Variable*

A key whose value indicates the item’s authentication scheme.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrAuthenticationType: CFString
```

## Discussion

The corresponding value is of type [`CFString`](../corefoundation/cfstring.md) and denotes the authentication scheme for this item (see [Authentication Type Values](item-attribute-keys-and-values.md#Authentication-Type-Values)).

> **Note**
>
>  For compatibility with earlier Keychain APIs, functions in [Keychain services](keychain-services.md) accept a [`CFNumber`](../corefoundation/cfnumber.md) for the authentication scheme. The number is a 32-bit integer that encodes the authentication scheme as a `FourCharCode`. In your code, use a [`CFString`](../corefoundation/cfstring.md) with one of the values from [Authentication Type Values](item-attribute-keys-and-values.md#Authentication-Type-Values) instead of a number.
