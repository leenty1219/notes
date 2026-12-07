---
title: "CMSampleBufferInvalidateCallback"
path: /documentation/coremedia/cmsamplebufferinvalidatecallback
url: https://developer.apple.com/documentation/coremedia/cmsamplebufferinvalidatecallback
kind: typealias
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferInvalidateCallback

*Type Alias*

Client callback called by [`CMSampleBufferInvalidate(_:)`](cmsamplebufferinvalidate(__)~ef88ea.md).

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias CMSampleBufferInvalidateCallback = (CMSampleBuffer, UInt64) -> Void
```

## Parameters

- `sbuf`: The `CMSampleBuffer` being invalidated.
- `invalidateRefCon`: Reference constant provided when the callback was set up.
