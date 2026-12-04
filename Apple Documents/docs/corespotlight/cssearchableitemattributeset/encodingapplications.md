---
title: "encodingApplications"
path: /documentation/corespotlight/cssearchableitemattributeset/encodingapplications
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemattributeset/encodingapplications
kind: property
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# encodingApplications

*Instance Property*

The name of the apps that converted the original content into a PDF stream.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
var encodingApplications: [String]? { get set }
```

## See Also

### Describing document content

- [`audiences`](audiences.md) — A class of entity for which the item is intended or useful.
- [`contentDescription`](contentdescription.md) — A description of the item’s content.
- [`creator`](creator.md) — The name of the app that created the content.
- [`fileSize`](filesize.md) — The size of the document file.
- [`fontNames`](fontnames.md) — An array of font names the document uses.
- [`identifier`](identifier.md) — A formal identifier that references the document the item represents.
- [`kind`](kind.md) — A description of the kind of document the item represents.
- [`pageCount`](pagecount.md) — The number of pages in the document.
- [`pageHeight`](pageheight.md) — The height of the document page, in points (72 points per inch).
- [`pageWidth`](pagewidth.md) — The width of the document page, in points (72 points per inch).
- [`securityMethod`](securitymethod.md) — The security method (a type of encryption) that protects the document file.
- [`subject`](subject.md) — The subject of the document.
- [`theme`](theme.md) — The theme of the document.
