---
title: "beginPage(mediaBox:)"
path: /documentation/coregraphics/cgcontext/beginpage(mediabox:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/beginpage(mediabox:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# beginPage(mediaBox:)

*Instance Method*

Starts a new page in a page-based graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func beginPage(mediaBox: UnsafePointer<CGRect>?)
```

## Parameters

- `mediaBox`: A rectangle defining the bounds of the new page, expressed in units of the default user space, or `NULL`. These bounds supersede any supplied for the media box when you created the context. If you pass `NULL`, Core Graphics uses the rectangle you supplied for the media box when the graphics context was created.

## Discussion

When using a graphics context that supports multiple pages, you should call this function together with [`endPage()`](endpage().md) to delineate the page boundaries in the output. In other words, each page should be bracketed by calls to `CGContextBeginPage` and `CGContextEndPage`. Core Graphics ignores all drawing operations performed outside a page boundary in a page-based context.

## See Also

### Managing a Page-Based Graphics Context

- [`endPage()`](endpage().md) — Ends the current page in a page-based graphics context.
