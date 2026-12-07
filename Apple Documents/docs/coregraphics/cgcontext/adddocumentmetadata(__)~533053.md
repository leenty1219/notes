---
title: "addDocumentMetadata(_:)"
path: /documentation/coregraphics/cgcontext/adddocumentmetadata(_:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/adddocumentmetadata(_:)
kind: method
module: Core Graphics
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# addDocumentMetadata(_:)

*Instance Method*

Associates custom metadata with the PDF document.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func addDocumentMetadata(_ metadata: CFData?)
```

## Parameters

- `metadata`: A stream of XML data that is formatted according to the Extensible Metadata Platform, as described in section 10.2.2., “Metadata Streams”, of the PDF 1.7 specification.

## See Also

### Managing a PDF Graphics Context

- [`beginPDFPage(_:)`](beginpdfpage(__)~75ec60.md) — Begins a new page in a PDF graphics context.
- [`endPDFPage()`](endpdfpage().md) — Ends the current page in the PDF graphics context.
- [`addDestination(_:at:)`](adddestination(__at_)~f9131b.md) — Sets a destination to jump to when a point in the current page of a PDF graphics context is clicked.
- [`setDestination(_:for:)`](setdestination(__for_)~6ac039.md) — Sets a destination to jump to when a rectangle in the current PDF page is clicked.
- [`setURL(_:for:)`](seturl(__for_)~4986cd.md) — Sets the URL associated with a rectangle in a PDF graphics context.
- [`closePDF()`](closepdf().md) — Closes a PDF document.
