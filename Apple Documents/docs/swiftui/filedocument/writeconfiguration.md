---
title: "FileDocument.WriteConfiguration"
path: /documentation/swiftui/filedocument/writeconfiguration
url: https://developer.apple.com/documentation/swiftui/filedocument/writeconfiguration
kind: typealias
module: SwiftUI
platforms: "iOS 14.0+ (deprecated 27.2), iPadOS 14.0+ (deprecated 27.2), Mac Catalyst 14.0+ (deprecated 27.2), macOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# FileDocument.WriteConfiguration

*Type Alias*

The configuration for writing document contents.

**Availability:** iOS 14.0+ (deprecated 27.2), iPadOS 14.0+ (deprecated 27.2), Mac Catalyst 14.0+ (deprecated 27.2), macOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
typealias WriteConfiguration = FileDocumentWriteConfiguration
```

## Discussion

This type is an alias for [`FileDocumentWriteConfiguration`](../filedocumentwriteconfiguration.md), which contains a content type and a file wrapper that you use to access the contents of a document file, if one already exists. You get a value of this type as an input to the [`fileWrapper(configuration:)`](filewrapper(configuration_)~2aa8a3.md) method.

## See Also

### Writing a document

- [`fileWrapper(configuration:)`](filewrapper(configuration_)~2aa8a3.md) — Serializes a document snapshot to a file wrapper. *(deprecated)*
- [`writableContentTypes`](writablecontenttypes.md) — The file types that the document supports saving or exporting to. *(deprecated)*
