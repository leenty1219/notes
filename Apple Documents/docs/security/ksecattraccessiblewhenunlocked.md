---
title: "kSecAttrAccessibleWhenUnlocked"
path: /documentation/security/ksecattraccessiblewhenunlocked
url: https://developer.apple.com/documentation/security/ksecattraccessiblewhenunlocked
kind: var
module: Security
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrAccessibleWhenUnlocked

*Global Variable*

The data in the keychain item can be accessed only while the device is unlocked by the user.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrAccessibleWhenUnlocked: CFString
```

## Discussion

This is recommended for items that need to be accessible only while the application is in the foreground. Items with this attribute migrate to a new device when using encrypted backups.

This is the default value for keychain items added without explicitly setting an accessibility constant.
