---
title: "closePDF()"
path: /documentation/coregraphics/cgcontext/closepdf()
url: https://developer.apple.com/documentation/coregraphics/cgcontext/closepdf()
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# closePDF()

*Instance Method*

Closes a PDF document.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func closePDF()
```

## Discussion

After closing the context, all pending data is written to the context destination, and the PDF file is completed. No additional data can be written to the destination context after the PDF document is closed.

## See Also

### Managing a PDF Graphics Context

- [`beginPDFPage(_:)`](beginpdfpage(__)~75ec60.md) — Begins a new page in a PDF graphics context.
- [`endPDFPage()`](endpdfpage().md) — Ends the current page in the PDF graphics context.
- [`addDestination(_:at:)`](adddestination(__at_)~f9131b.md) — Sets a destination to jump to when a point in the current page of a PDF graphics context is clicked.
- [`setDestination(_:for:)`](setdestination(__for_)~6ac039.md) — Sets a destination to jump to when a rectangle in the current PDF page is clicked.
- [`setURL(_:for:)`](seturl(__for_)~4986cd.md) — Sets the URL associated with a rectangle in a PDF graphics context.
- [`addDocumentMetadata(_:)`](adddocumentmetadata(__)~533053.md) — Associates custom metadata with the PDF document.
