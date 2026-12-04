---
title: "CVEAGLContext"
path: /documentation/corevideo/cveaglcontext
url: https://developer.apple.com/documentation/corevideo/cveaglcontext
kind: typealias
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, tvOS 9.0+, visionOS 1.0+"
---

# CVEAGLContext

*Type Alias*

A type that resolves to an [`EAGLContext`](../opengles/eaglcontext.md) pointer when appropriate.

**Availability:** iOS 4.0+, iPadOS 4.0+, tvOS 9.0+, visionOS 1.0+

```swift
typealias CVEAGLContext = EAGLContext
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS*

```swift
typealias CVEAGLContext = UnsafeMutableRawPointer
```
*Platforms: visionOS*

## Discussion

Core Video can be included in procedural C projects as well as Objective-C projects, so this type resolves to `void *` when using the former.

## See Also

### Data Types

- [`CVOpenGLESTextureCache`](cvopenglestexturecache.md)
