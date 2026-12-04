---
title: "CGPDFDocumentRelease"
path: /documentation/coregraphics/cgpdfdocumentrelease
url: https://developer.apple.com/documentation/coregraphics/cgpdfdocumentrelease
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFDocumentRelease

*Function*

Decrements the retain count of a PDF document.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGPDFDocumentRelease(CGPDFDocumentRef document);
```

## Parameters

- `document`: The PDF document to release.

## Discussion

This function is equivalent to [`CFRelease`](../corefoundation/cfrelease.md), except that it does not cause an error if the `document` parameter is `NULL`.

## See Also

### Retaining and Releasing PDF Documents

- [`CGPDFDocumentRetain`](cgpdfdocumentretain.md) — Increments the retain count of a Core Graphics PDF document.
