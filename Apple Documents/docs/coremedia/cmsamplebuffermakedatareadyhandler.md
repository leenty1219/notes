---
title: "CMSampleBufferMakeDataReadyHandler"
path: /documentation/coremedia/cmsamplebuffermakedatareadyhandler
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffermakedatareadyhandler
kind: typealias
module: Core Media
platforms: "iOS 12.2+, iPadOS 12.2+, Mac Catalyst 13.1+, macOS 10.14.4+, tvOS 12.2+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferMakeDataReadyHandler

*Type Alias*

A block the system calls to make the sample buffer ready for use.

**Availability:** iOS 12.2+, iPadOS 12.2+, Mac Catalyst 13.1+, macOS 10.14.4+, tvOS 12.2+, visionOS 1.0+, watchOS 6.0+

```swift
typealias CMSampleBufferMakeDataReadyHandler = (CMSampleBuffer) -> OSStatus
```

## Parameters

- `sbuf`: The sample buffer to make ready.
