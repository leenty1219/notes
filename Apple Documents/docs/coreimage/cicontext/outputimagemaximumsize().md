---
title: "outputImageMaximumSize()"
path: /documentation/coreimage/cicontext/outputimagemaximumsize()
url: https://developer.apple.com/documentation/coreimage/cicontext/outputimagemaximumsize()
kind: method
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, tvOS, visionOS 1.0+"
---

# outputImageMaximumSize()

*Instance Method*

Returns the maximum size allowed for any image created by the context.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, tvOS, visionOS 1.0+

```swift
func outputImageMaximumSize() -> CGSize
```

## Discussion

Some contexts limit the maximum size of an image that can be created by them. For example, the maximum size might reflect a limitation in the underlying graphics hardware.

## See Also

### Determining the Allowed Extents for Images Used by a Context

- [`inputImageMaximumSize()`](inputimagemaximumsize().md) — Returns the maximum size allowed for any image rendered into the context.
