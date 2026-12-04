---
title: "size"
path: /documentation/coremedia/cmsamplebuffer/sampleproperties/size
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/sampleproperties/size
kind: property
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# size

*Instance Property*

Size in bytes of the sample.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var size: Int?
```

## Discussion

The size of the sample is only applicable for buffers carrying data blocks. For pixel buffers and tagged buffers, the size should be set to `nil`.
