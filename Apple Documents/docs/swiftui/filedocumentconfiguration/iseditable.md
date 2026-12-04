---
title: "isEditable"
path: /documentation/swiftui/filedocumentconfiguration/iseditable
url: https://developer.apple.com/documentation/swiftui/filedocumentconfiguration/iseditable
kind: property
module: SwiftUI
platforms: "iOS 14.0+ (deprecated 27.2), iPadOS 14.0+ (deprecated 27.2), Mac Catalyst 14.0+ (deprecated 27.2), macOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# isEditable

*Instance Property*

A Boolean that indicates whether you can edit the document.

**Availability:** iOS 14.0+ (deprecated 27.2), iPadOS 14.0+ (deprecated 27.2), Mac Catalyst 14.0+ (deprecated 27.2), macOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
var isEditable: Bool
```

## Discussion

This value is `false` if the document is in viewing mode, or if the file is not writable.

## See Also

### Getting document properties

- [`fileURL`](fileurl.md) — The URL of the open file document. *(deprecated)*
