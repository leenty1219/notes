---
title: "CMSampleBufferInvalidateHandler"
path: /documentation/coremedia/cmsamplebufferinvalidatehandler
url: https://developer.apple.com/documentation/coremedia/cmsamplebufferinvalidatehandler
kind: typealias
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferInvalidateHandler

*Type Alias*

Client callback called by [`CMSampleBufferInvalidate(_:)`](cmsamplebufferinvalidate(__)~ef88ea.md).

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias CMSampleBufferInvalidateHandler = (CMSampleBuffer) -> Void
```

## Parameters

- `sbuf`: The `CMSampleBuffer` being invalidated.
