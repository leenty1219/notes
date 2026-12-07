---
title: "CGBitmapContextCreateAdaptive"
path: /documentation/coregraphics/cgbitmapcontextcreateadaptive
url: https://developer.apple.com/documentation/coregraphics/cgbitmapcontextcreateadaptive
kind: func
module: Core Graphics
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CGBitmapContextCreateAdaptive

*Function*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```occ
extern CGContextRefCGBitmapContextCreateAdaptive(size_t width, size_t height, CFDictionaryRef auxiliaryInfo, bool (^onResolve)(const CGContentInfo *, CGBitmapParameters *), CGRenderingBufferProviderRef (^onAllocate)(const CGContentInfo *, const CGBitmapParameters *), void (^onFree)(CGRenderingBufferProviderRef , const CGContentInfo *, const CGBitmapParameters *), void (^onError)(CFErrorRef , const CGContentInfo *, const CGBitmapParameters *));
```
