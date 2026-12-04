---
title: "kSecAttrAccessibleWhenUnlockedThisDeviceOnly"
path: /documentation/security/ksecattraccessiblewhenunlockedthisdeviceonly
url: https://developer.apple.com/documentation/security/ksecattraccessiblewhenunlockedthisdeviceonly
kind: var
module: Security
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrAccessibleWhenUnlockedThisDeviceOnly

*Global Variable*

The data in the keychain item can be accessed only while the device is unlocked by the user.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrAccessibleWhenUnlockedThisDeviceOnly: CFString
```

## Mentioned in

- [Protecting keys with the Secure Enclave](protecting-keys-with-the-secure-enclave.md)

## Discussion

This is recommended for items that need to be accessible only while the application is in the foreground. Items with this attribute *do not* migrate to a new device. Thus, after restoring from a backup of a different device, these items will not be present.
