---
title: "content"
path: /documentation/coremedia/cmreadysamplebuffer/content-14qb7
url: https://developer.apple.com/documentation/coremedia/cmreadysamplebuffer/content-14qb7
kind: property
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# content

*Instance Property*

Payload containing the samples.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var content: CMSampleBuffer.DynamicContent { get set }
```

## Discussion

The content type of the sample buffer can not be changed by assigning different content.
