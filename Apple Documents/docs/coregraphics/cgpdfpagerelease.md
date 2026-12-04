---
title: "CGPDFPageRelease"
path: /documentation/coregraphics/cgpdfpagerelease
url: https://developer.apple.com/documentation/coregraphics/cgpdfpagerelease
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFPageRelease

*Function*

Decrements the retain count of a PDF page.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGPDFPageRelease(CGPDFPageRef page);
```

## Parameters

- `page`: A PDF page.

## Discussion

This function is equivalent to [`CFRelease`](../corefoundation/cfrelease.md), except that it does not cause an error if the `page` parameter is `NULL`.

## See Also

### Retaining and Releasing a PDF Page

- [`CGPDFPageRetain`](cgpdfpageretain.md) — Increments the retain count of a PDF page.
