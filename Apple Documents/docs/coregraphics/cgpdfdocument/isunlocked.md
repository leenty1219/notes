---
title: "isUnlocked"
path: /documentation/coregraphics/cgpdfdocument/isunlocked
url: https://developer.apple.com/documentation/coregraphics/cgpdfdocument/isunlocked
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# isUnlocked

*Instance Property*

Returns whether the specified PDF document is currently unlocked.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var isUnlocked: Bool { get }
```

## Discussion

There are two possible reasons why a PDF document is unlocked:

- The document is not encrypted.
- The document is encrypted, and a valid password was previously specified using [`unlockWithPassword(_:)`](unlockwithpassword(__)~bd9a41.md).

## See Also

### Working with an Encrypted PDF Document

- [`isEncrypted`](isencrypted.md) — Returns whether the specified PDF file is encrypted.
- [`allowsCopying`](allowscopying.md) — Returns whether the specified PDF document allows copying.
- [`allowsPrinting`](allowsprinting.md) — Returns whether a PDF document allows printing.
- [`unlockWithPassword(_:)`](unlockwithpassword(__)~bd9a41.md) — Unlocks an encrypted PDF document when a valid password is supplied.
