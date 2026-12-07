---
title: "withUnsafeBackingIOSurfaceIfPresent(_:)"
path: /documentation/corevideo/cvpixelbufferrepresentable/withunsafebackingiosurfaceifpresent(_:)
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferrepresentable/withunsafebackingiosurfaceifpresent(_:)
kind: method
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# withUnsafeBackingIOSurfaceIfPresent(_:)

*Instance Method*

Access the IOSurface backing the pixel buffer if present.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func withUnsafeBackingIOSurfaceIfPresent<R>(_ block: (IOSurface) throws -> sending R) rethrows -> sending R?
```
