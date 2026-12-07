---
title: "allowsCopying"
path: /documentation/coregraphics/cgpdfdocument/allowscopying
url: https://developer.apple.com/documentation/coregraphics/cgpdfdocument/allowscopying
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# allowsCopying

*Instance Property*

Returns whether the specified PDF document allows copying.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var allowsCopying: Bool { get }
```

## Discussion

If the document is encrypted and the current password doesn’t grant permission to perform copying, this returns [`false`](../../swift/false.md).

## See Also

### Working with an Encrypted PDF Document

- [`isEncrypted`](isencrypted.md) — Returns whether the specified PDF file is encrypted.
- [`allowsPrinting`](allowsprinting.md) — Returns whether a PDF document allows printing.
- [`isUnlocked`](isunlocked.md) — Returns whether the specified PDF document is currently unlocked.
- [`unlockWithPassword(_:)`](unlockwithpassword(__)~bd9a41.md) — Unlocks an encrypted PDF document when a valid password is supplied.
