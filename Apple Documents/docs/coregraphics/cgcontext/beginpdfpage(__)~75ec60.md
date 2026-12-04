---
title: "beginPDFPage(_:)"
path: /documentation/coregraphics/cgcontext/beginpdfpage(_:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/beginpdfpage(_:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# beginPDFPage(_:)

*Instance Method*

Begins a new page in a PDF graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func beginPDFPage(_ pageInfo: CFDictionary?)
```

## Parameters

- `pageInfo`: A dictionary that contains key-value pairs that define the page properties.

## Discussion

You must call the function [`endPDFPage()`](endpdfpage().md) to signal the end of the page.

## See Also

### Managing a PDF Graphics Context

- [`endPDFPage()`](endpdfpage().md) — Ends the current page in the PDF graphics context.
- [`addDestination(_:at:)`](adddestination(__at_)~f9131b.md) — Sets a destination to jump to when a point in the current page of a PDF graphics context is clicked.
- [`setDestination(_:for:)`](setdestination(__for_)~6ac039.md) — Sets a destination to jump to when a rectangle in the current PDF page is clicked.
- [`setURL(_:for:)`](seturl(__for_)~4986cd.md) — Sets the URL associated with a rectangle in a PDF graphics context.
- [`addDocumentMetadata(_:)`](adddocumentmetadata(__)~533053.md) — Associates custom metadata with the PDF document.
- [`closePDF()`](closepdf().md) — Closes a PDF document.
