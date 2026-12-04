---
title: "hevcTemporalSubLayerAccess"
path: /documentation/coremedia/cmsamplebuffer/sampleattachments-swift.struct/hevctemporalsublayeraccess
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/sampleattachments-swift.struct/hevctemporalsublayeraccess
kind: property
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# hevcTemporalSubLayerAccess

*Instance Property*

Indicates a temporal sublayer access grouping.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var hevcTemporalSubLayerAccess: Bool { get set }
```

## Discussion

Corresponds to ‘tsas’ sample group.

This attachment is read from and written to media files as specified in ISO/IEC 14496-15 section 8.4.6 Temporal sub-layer access sample grouping.
