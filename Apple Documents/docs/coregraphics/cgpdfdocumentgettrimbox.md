---
title: "CGPDFDocumentGetTrimBox"
path: /documentation/coregraphics/cgpdfdocumentgettrimbox
url: https://developer.apple.com/documentation/coregraphics/cgpdfdocumentgettrimbox
kind: func
module: Core Graphics
platforms: "macOS 10.0+ (deprecated 10.5)"
---

# CGPDFDocumentGetTrimBox

*Function*

Returns the trim box of a page in a PDF document.

**Availability:** macOS 10.0+ (deprecated 10.5)

```occ
extern CGRect CGPDFDocumentGetTrimBox(CGPDFDocumentRef document, int page);
```

## Parameters

- `document`: The PDF document to examine.
- `page`: A value specifying the number of the page to examine.

## Return Value

Returns a rectangle that represents the trim box for the specified page, expressed in default PDF user space units (points).

## Discussion

The replacement function for this one is [`getBoxRect(_:)`](cgpdfpage/getboxrect(__)~34ff93.md), which gets the rectangle associated with a type of box (art, media, crop, bleed trim) that represents a content region or page dimensions of a PDF page. For more information see [`CGPDFPage`](cgpdfpage.md).

The trim box defines the intended dimensions of the finished page after trimming. It may be smaller than the media box, to allow for production-related content such as printing instructions, cut marks, or color bars. The default value is the page’s crop box.

## See Also

### Getting Page Information

- [`CGPDFDocumentGetArtBox`](cgpdfdocumentgetartbox.md) — Returns the art box of a page in a PDF document. *(deprecated)*
- [`CGPDFDocumentGetBleedBox`](cgpdfdocumentgetbleedbox.md) — Returns the bleed box of a page in a PDF document. *(deprecated)*
- [`CGPDFDocumentGetCropBox`](cgpdfdocumentgetcropbox.md) — Returns the crop box of a page in a PDF document. *(deprecated)*
- [`CGPDFDocumentGetMediaBox`](cgpdfdocumentgetmediabox.md) — Returns the media box of a page in a PDF document. *(deprecated)*
- [`CGPDFDocumentGetRotationAngle`](cgpdfdocumentgetrotationangle.md) — Returns the rotation angle of a page in a PDF document. *(deprecated)*
