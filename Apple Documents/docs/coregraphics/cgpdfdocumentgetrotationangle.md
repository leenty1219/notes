---
title: "CGPDFDocumentGetRotationAngle"
path: /documentation/coregraphics/cgpdfdocumentgetrotationangle
url: https://developer.apple.com/documentation/coregraphics/cgpdfdocumentgetrotationangle
kind: func
module: Core Graphics
platforms: "macOS 10.0+ (deprecated 10.5)"
---

# CGPDFDocumentGetRotationAngle

*Function*

Returns the rotation angle of a page in a PDF document.

**Availability:** macOS 10.0+ (deprecated 10.5)

```occ
extern int CGPDFDocumentGetRotationAngle(CGPDFDocumentRef document, int page);
```

## Parameters

- `document`: The PDF document to examine.
- `page`: An integer that specifies the number of the page to examine.

## Return Value

The rotation angle of the page, expressed in degrees. If the specified page does not exist, returns `0`.

## Discussion

The replacement function for this one is [`rotationAngle`](cgpdfpage/rotationangle.md). For more information see [`CGPDFPage`](cgpdfpage.md).

## See Also

### Getting Page Information

- [`CGPDFDocumentGetArtBox`](cgpdfdocumentgetartbox.md) — Returns the art box of a page in a PDF document. *(deprecated)*
- [`CGPDFDocumentGetBleedBox`](cgpdfdocumentgetbleedbox.md) — Returns the bleed box of a page in a PDF document. *(deprecated)*
- [`CGPDFDocumentGetCropBox`](cgpdfdocumentgetcropbox.md) — Returns the crop box of a page in a PDF document. *(deprecated)*
- [`CGPDFDocumentGetMediaBox`](cgpdfdocumentgetmediabox.md) — Returns the media box of a page in a PDF document. *(deprecated)*
- [`CGPDFDocumentGetTrimBox`](cgpdfdocumentgettrimbox.md) — Returns the trim box of a page in a PDF document. *(deprecated)*
