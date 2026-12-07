---
title: "CGPDFDocumentGetBleedBox"
path: /documentation/coregraphics/cgpdfdocumentgetbleedbox
url: https://developer.apple.com/documentation/coregraphics/cgpdfdocumentgetbleedbox
kind: func
module: Core Graphics
platforms: "macOS 10.0+ (deprecated 10.5)"
---

# CGPDFDocumentGetBleedBox

*Function*

Returns the bleed box of a page in a PDF document.

**Availability:** macOS 10.0+ (deprecated 10.5)

```occ
extern CGRect CGPDFDocumentGetBleedBox(CGPDFDocumentRef document, int page);
```

## Parameters

- `document`: The PDF document to examine.
- `page`: An integer that specifies the number of the page to examine.

## Return Value

A rectangle that represents the bleed box for the specified page, expressed in default PDF user space units (points).

## Discussion

The replacement function for this one is [`getBoxRect(_:)`](cgpdfpage/getboxrect(__)~34ff93.md), which gets the rectangle associated with a type of box (art, media, crop, bleed trim) that represents a content region or page dimensions of a PDF page. For more information see [`CGPDFPage`](cgpdfpage.md).

The bleed box defines the bounds to which the contents of the page should be clipped when output in a production environment. The default value is the page’s crop box.

## See Also

### Getting Page Information

- [`CGPDFDocumentGetArtBox`](cgpdfdocumentgetartbox.md) — Returns the art box of a page in a PDF document. *(deprecated)*
- [`CGPDFDocumentGetCropBox`](cgpdfdocumentgetcropbox.md) — Returns the crop box of a page in a PDF document. *(deprecated)*
- [`CGPDFDocumentGetMediaBox`](cgpdfdocumentgetmediabox.md) — Returns the media box of a page in a PDF document. *(deprecated)*
- [`CGPDFDocumentGetRotationAngle`](cgpdfdocumentgetrotationangle.md) — Returns the rotation angle of a page in a PDF document. *(deprecated)*
- [`CGPDFDocumentGetTrimBox`](cgpdfdocumentgettrimbox.md) — Returns the trim box of a page in a PDF document. *(deprecated)*
