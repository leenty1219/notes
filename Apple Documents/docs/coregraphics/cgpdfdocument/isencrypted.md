---
title: "isEncrypted"
path: /documentation/coregraphics/cgpdfdocument/isencrypted
url: https://developer.apple.com/documentation/coregraphics/cgpdfdocument/isencrypted
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# isEncrypted

*Instance Property*

Returns whether the specified PDF file is encrypted.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var isEncrypted: Bool { get }
```

## Discussion

If the document is encrypted, a password must be supplied before certain operations are enabled. For more information, see [`unlockWithPassword(_:)`](unlockwithpassword(__)~bd9a41.md).

## See Also

### Working with an Encrypted PDF Document

- [`allowsCopying`](allowscopying.md) — Returns whether the specified PDF document allows copying.
- [`allowsPrinting`](allowsprinting.md) — Returns whether a PDF document allows printing.
- [`isUnlocked`](isunlocked.md) — Returns whether the specified PDF document is currently unlocked.
- [`unlockWithPassword(_:)`](unlockwithpassword(__)~bd9a41.md) — Unlocks an encrypted PDF document when a valid password is supplied.
