---
title: "init(itemContentType:)"
path: /documentation/corespotlight/cssearchableitemattributeset/init(itemcontenttype:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemattributeset/init(itemcontenttype:)
kind: init
module: Core Spotlight
platforms: "iOS 9.0+ (deprecated 27.2), iPadOS 9.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.11+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# init(itemContentType:)

*Initializer*

Creates an attribute set for the specified content type.

**Availability:** iOS 9.0+ (deprecated 27.2), iPadOS 9.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.11+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
init(itemContentType: String)
```

## Parameters

- `itemContentType`: The uniform type identifier of the content. For example, `kUTTypePNG` or `kUTTypeMovie`.

## Return Value

An attribute set that represents an item of the specified content type.
