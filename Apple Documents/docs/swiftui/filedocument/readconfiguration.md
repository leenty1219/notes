---
title: "FileDocument.ReadConfiguration"
path: /documentation/swiftui/filedocument/readconfiguration
url: https://developer.apple.com/documentation/swiftui/filedocument/readconfiguration
kind: typealias
module: SwiftUI
platforms: "iOS 14.0+ (deprecated 27.2), iPadOS 14.0+ (deprecated 27.2), Mac Catalyst 14.0+ (deprecated 27.2), macOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# FileDocument.ReadConfiguration

*Type Alias*

The configuration for reading document contents.

**Availability:** iOS 14.0+ (deprecated 27.2), iPadOS 14.0+ (deprecated 27.2), Mac Catalyst 14.0+ (deprecated 27.2), macOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
typealias ReadConfiguration = FileDocumentReadConfiguration
```

## Discussion

This type is an alias for [`FileDocumentReadConfiguration`](../filedocumentreadconfiguration.md), which contains a content type and a file wrapper that you use to access the contents of a document file. You get a value of this type as an input to the [`init(configuration:)`](init(configuration_)~7890ba.md) initializer. Use it to load a document from a file.

## See Also

### Reading a document

- [`init(configuration:)`](init(configuration_)~7890ba.md) — Creates a document and initializes it with the contents of a file. *(deprecated)*
- [`readableContentTypes`](readablecontenttypes.md) — The file and data types that the document reads from. *(deprecated)*
