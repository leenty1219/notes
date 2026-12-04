---
title: "init(contentType:)"
path: /documentation/corespotlight/cssearchableitemattributeset/init(contenttype:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemattributeset/init(contenttype:)
kind: init
module: Core Spotlight
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# init(contentType:)

*Initializer*

Creates an attribute set for the specified content type.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
init(contentType: UTType)
```

## Parameters

- `contentType`: The type of the content. For example, [`png`](../../uniformtypeidentifiers/uttype-swift.struct/png.md) or [`movie`](../../uniformtypeidentifiers/uttype-swift.struct/movie.md).

## Return Value

An attribute set that represents an item of the specified content type.

## See Also

### Creating an attribute set

- [`init(coder:)`](init(coder_)~4dd5ba.md)
