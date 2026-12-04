---
title: "ageOutDuration"
path: /documentation/corevideo/cvmutablepixelbuffer/pool/configuration/ageoutduration
url: https://developer.apple.com/documentation/corevideo/cvmutablepixelbuffer/pool/configuration/ageoutduration
kind: property
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# ageOutDuration

*Instance Property*

Backing memory of released buffers is kept around for this duration before being freed (default is 1 second). If set to 0, the backing memory of released buffers is freed immediately.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var ageOutDuration: TimeInterval
```
