---
title: "kSecAttrAccessGroupToken"
path: /documentation/security/ksecattraccessgrouptoken
url: https://developer.apple.com/documentation/security/ksecattraccessgrouptoken
kind: var
module: Security
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# kSecAttrAccessGroupToken

*Global Variable*

The access group containing items provided by external tokens.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
let kSecAttrAccessGroupToken: CFString
```

## Discussion

Use this access group identifier as the value for the [`kSecAttrAccessGroup`](ksecattraccessgroup.md) attribute in a keychain query to access external tokens such as smart cards. Access to this group is granted by default and does not require an explicit entry in your app’s [`Keychain Access Groups Entitlement`](../bundleresources/entitlements/keychain-access-groups.md).
