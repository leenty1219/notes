---
title: "fileURL"
path: /documentation/swiftui/documentconfiguration/fileurl
url: https://developer.apple.com/documentation/swiftui/documentconfiguration/fileurl
kind: property
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# fileURL

*Instance Property*

A URL of an open document.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var fileURL: URL? { get }
```

## Discussion

If the document has never been saved, returns `nil`.

## See Also

### Getting configuration values

- [`isEditable`](iseditable.md) — A Boolean value that indicates whether you can edit the document.
