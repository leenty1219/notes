---
title: "CGPDFDocumentGetMediaBox"
path: /documentation/coregraphics/cgpdfdocumentgetmediabox
url: https://developer.apple.com/documentation/coregraphics/cgpdfdocumentgetmediabox
kind: func
module: Core Graphics
platforms: "macOS 10.0+ (deprecated 10.5)"
---

# CGPDFDocumentGetMediaBox

*Function*

Returns the media box of a page in a PDF document.

**Availability:** macOS 10.0+ (deprecated 10.5)

```occ
extern CGRect CGPDFDocumentGetMediaBox(CGPDFDocumentRef document, int page);
```

## Parameters

- `document`: The PDF document to examine.
- `page`: An integer that specifies the number of the page to examine.

## Return Value

A rectangle that represents the media box for the specified page, expressed in default PDF user space units (points).

## Discussion

The replacement function for this one is [`getBoxRect(_:)`](cgpdfpage/getboxrect(__)~34ff93.md), which gets the rectangle associated with a type of box (art, media, crop, bleed trim) that represents a content region or page dimensions of a PDF page. For more information see [`CGPDFPage`](cgpdfpage.md).

The media box defines the location and size of the physical medium on which the page is intended to be displayed or printed. For example, if the page size is 8.5 by 11 inches, this function returns the coordinate pairs `(0,0)` and (`612,792)`.

## See Also

### Getting Page Information

- [`CGPDFDocumentGetArtBox`](cgpdfdocumentgetartbox.md) — Returns the art box of a page in a PDF document. *(deprecated)*
- [`CGPDFDocumentGetBleedBox`](cgpdfdocumentgetbleedbox.md) — Returns the bleed box of a page in a PDF document. *(deprecated)*
- [`CGPDFDocumentGetCropBox`](cgpdfdocumentgetcropbox.md) — Returns the crop box of a page in a PDF document. *(deprecated)*
- [`CGPDFDocumentGetRotationAngle`](cgpdfdocumentgetrotationangle.md) — Returns the rotation angle of a page in a PDF document. *(deprecated)*
- [`CGPDFDocumentGetTrimBox`](cgpdfdocumentgettrimbox.md) — Returns the trim box of a page in a PDF document. *(deprecated)*
