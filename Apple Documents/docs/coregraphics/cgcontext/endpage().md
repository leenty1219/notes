---
title: "endPage()"
path: /documentation/coregraphics/cgcontext/endpage()
url: https://developer.apple.com/documentation/coregraphics/cgcontext/endpage()
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# endPage()

*Instance Method*

Ends the current page in a page-based graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func endPage()
```

## Discussion

When using a graphics context that supports multiple pages, you should call this function to terminate drawing in the current page.

## See Also

### Managing a Page-Based Graphics Context

- [`beginPage(mediaBox:)`](beginpage(mediabox_)~2d4c4c.md) — Starts a new page in a page-based graphics context.
