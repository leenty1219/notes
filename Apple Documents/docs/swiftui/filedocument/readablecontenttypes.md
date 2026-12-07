---
title: "readableContentTypes"
path: /documentation/swiftui/filedocument/readablecontenttypes
url: https://developer.apple.com/documentation/swiftui/filedocument/readablecontenttypes
kind: property
module: SwiftUI
platforms: "iOS 14.0+ (deprecated 27.2), iPadOS 14.0+ (deprecated 27.2), Mac Catalyst 14.0+ (deprecated 27.2), macOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# readableContentTypes

*Type Property*

The file and data types that the document reads from.

**Availability:** iOS 14.0+ (deprecated 27.2), iPadOS 14.0+ (deprecated 27.2), Mac Catalyst 14.0+ (deprecated 27.2), macOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
static var readableContentTypes: [UTType] { get }
```

## Discussion

Define this list to indicate the content types that your document can read. By default, SwiftUI assumes that your document can also write the same set of content types. If you need to indicate a different set of types for writing files, define the [`writableContentTypes`](writablecontenttypes.md) property in addition to this property.

## See Also

### Reading a document

- [`init(configuration:)`](init(configuration_)~7890ba.md) — Creates a document and initializes it with the contents of a file. *(deprecated)*
- [`FileDocument.ReadConfiguration`](readconfiguration.md) — The configuration for reading document contents. *(deprecated)*
