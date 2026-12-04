---
title: "setDestination(_:for:)"
path: /documentation/coregraphics/cgcontext/setdestination(_:for:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/setdestination(_:for:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setDestination(_:for:)

*Instance Method*

Sets a destination to jump to when a rectangle in the current PDF page is clicked.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setDestination(_ name: CFString, for rect: CGRect)
```

## Parameters

- `name`: A destination name.
- `rect`: A rectangle that specifies an area of the current page of a PDF graphics context. The rectangle is specified in default user space (not device space).

## See Also

### Managing a PDF Graphics Context

- [`beginPDFPage(_:)`](beginpdfpage(__)~75ec60.md) — Begins a new page in a PDF graphics context.
- [`endPDFPage()`](endpdfpage().md) — Ends the current page in the PDF graphics context.
- [`addDestination(_:at:)`](adddestination(__at_)~f9131b.md) — Sets a destination to jump to when a point in the current page of a PDF graphics context is clicked.
- [`setURL(_:for:)`](seturl(__for_)~4986cd.md) — Sets the URL associated with a rectangle in a PDF graphics context.
- [`addDocumentMetadata(_:)`](adddocumentmetadata(__)~533053.md) — Associates custom metadata with the PDF document.
- [`closePDF()`](closepdf().md) — Closes a PDF document.
