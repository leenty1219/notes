---
title: "setURL(_:for:)"
path: /documentation/coregraphics/cgcontext/seturl(_:for:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/seturl(_:for:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setURL(_:for:)

*Instance Method*

Sets the URL associated with a rectangle in a PDF graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setURL(_ url: CFURL, for rect: CGRect)
```

## Parameters

- `url`: A URL that specifies the destination of the contents associated with the rectangle.
- `rect`: A rectangle specified in default user space (not device space).

## See Also

### Managing a PDF Graphics Context

- [`beginPDFPage(_:)`](beginpdfpage(__)~75ec60.md) — Begins a new page in a PDF graphics context.
- [`endPDFPage()`](endpdfpage().md) — Ends the current page in the PDF graphics context.
- [`addDestination(_:at:)`](adddestination(__at_)~f9131b.md) — Sets a destination to jump to when a point in the current page of a PDF graphics context is clicked.
- [`setDestination(_:for:)`](setdestination(__for_)~6ac039.md) — Sets a destination to jump to when a rectangle in the current PDF page is clicked.
- [`addDocumentMetadata(_:)`](adddocumentmetadata(__)~533053.md) — Associates custom metadata with the PDF document.
- [`closePDF()`](closepdf().md) — Closes a PDF document.
