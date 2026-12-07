---
title: "contentType"
path: /documentation/coremedia/cmreadysamplebuffer/contenttype
url: https://developer.apple.com/documentation/coremedia/cmreadysamplebuffer/contenttype
kind: property
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# contentType

*Instance Property*

Type of the content carried by this sample buffer

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var contentType: CMSampleBuffer.ContentType { get }
```

## Discussion

The content type of the sample buffer can not be changed by assigning a different content, even if content is Dynamic.
