---
title: "kSecAttrAccessibleAlwaysThisDeviceOnly"
path: /documentation/security/ksecattraccessiblealwaysthisdeviceonly
url: https://developer.apple.com/documentation/security/ksecattraccessiblealwaysthisdeviceonly
kind: var
module: Security
platforms: "iOS 4.0+ (deprecated 12.0), iPadOS 4.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 5.0)"
---

# kSecAttrAccessibleAlwaysThisDeviceOnly

*Global Variable*

The data in the keychain item can always be accessed regardless of whether the device is locked.

**Availability:** iOS 4.0+ (deprecated 12.0), iPadOS 4.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 5.0)

```swift
let kSecAttrAccessibleAlwaysThisDeviceOnly: CFString
```

## Discussion

This is not recommended for application use. Items with this attribute *do not* migrate to a new device. Thus, after restoring from a backup of a different device, these items will not be present.
