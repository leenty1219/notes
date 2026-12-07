---
title: "document"
path: /documentation/swiftui/filedocumentconfiguration/document
url: https://developer.apple.com/documentation/swiftui/filedocumentconfiguration/document
kind: property
module: SwiftUI
platforms: "iOS 14.0+ (deprecated 27.2), iPadOS 14.0+ (deprecated 27.2), Mac Catalyst 14.0+ (deprecated 27.2), macOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# document

*Instance Property*

The current document model.

**Availability:** iOS 14.0+ (deprecated 27.2), iPadOS 14.0+ (deprecated 27.2), Mac Catalyst 14.0+ (deprecated 27.2), macOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
@Binding var document: Document { get nonmutating set }
```

## Discussion

Setting a new value marks the document as having changes for later saving and registers an undo action to restore the model to its previous value.

If [`isEditable`](iseditable.md) is `false`, setting a new value has no effect because the document is in viewing mode.

## See Also

### Getting and setting the document

- [`$document`]($document.md) *(deprecated)*
