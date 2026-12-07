---
title: "allowsPrinting"
path: /documentation/coregraphics/cgpdfdocument/allowsprinting
url: https://developer.apple.com/documentation/coregraphics/cgpdfdocument/allowsprinting
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# allowsPrinting

*Instance Property*

Returns whether a PDF document allows printing.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var allowsPrinting: Bool { get }
```

## Discussion

If the document is encrypted and the current password doesn’t grant permission to perform printing, this returns [`false`](../../swift/false.md).

## See Also

### Working with an Encrypted PDF Document

- [`isEncrypted`](isencrypted.md) — Returns whether the specified PDF file is encrypted.
- [`allowsCopying`](allowscopying.md) — Returns whether the specified PDF document allows copying.
- [`isUnlocked`](isunlocked.md) — Returns whether the specified PDF document is currently unlocked.
- [`unlockWithPassword(_:)`](unlockwithpassword(__)~bd9a41.md) — Unlocks an encrypted PDF document when a valid password is supplied.
