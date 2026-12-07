---
title: "beginDocument"
path: /documentation/coregraphics/cgpsconvertercallbacks/begindocument
url: https://developer.apple.com/documentation/coregraphics/cgpsconvertercallbacks/begindocument
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# beginDocument

*Instance Property*

The callback called at the beginning of the conversion of the PostScript document, or `NULL`.

**Availability:** Mac Catalyst, macOS

```swift
var beginDocument: CGPSConverterBeginDocumentCallback?
```

## See Also

### Instance Properties

- [`beginPage`](beginpage.md) — The callback called at the start of the conversion of each page in the PostScript document, or `NULL`.
- [`endDocument`](enddocument.md) — The callback called at the end of conversion of the PostScript document, or `NULL`.
- [`endPage`](endpage.md) — The callback called at the end of the conversion of each page in the PostScript document, or `NULL`.
- [`noteMessage`](notemessage.md) — The callback called to pass any messages that might result during the conversion, or `NULL`.
- [`noteProgress`](noteprogress.md) — The callback called periodically during the conversion to indicate that conversion is proceeding, or `NULL`.
- [`releaseInfo`](releaseinfo.md) — The callback called when the converter is deallocated, or `NULL`.
- [`version`](version.md) — The version number of the structure passed in as a parameter to the converter creation functions. The structure defined below is version `0`.
