---
title: "readEncryptionRequired"
path: /documentation/corebluetooth/cbattributepermissions/readencryptionrequired
url: https://developer.apple.com/documentation/corebluetooth/cbattributepermissions/readencryptionrequired
kind: property
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# readEncryptionRequired

*Type Property*

A permission that indicates only trusted devices can read the attribute’s value.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var readEncryptionRequired: CBAttributePermissions { get }
```

## See Also

### Permissions

- [`readable`](readable.md) — A permission that indicates a peripheral can read the attribute’s value.
- [`writeable`](writeable.md) — A permission that indicates a peripheral can write the attribute’s value.
- [`writeEncryptionRequired`](writeencryptionrequired.md) — A permission that indicates only trusted devices can write the attribute’s value.
