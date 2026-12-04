---
title: "hevcStepwiseTemporalSubLayerAccess"
path: /documentation/coremedia/cmsamplebuffer/sampleattachments-swift.struct/hevcstepwisetemporalsublayeraccess
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/sampleattachments-swift.struct/hevcstepwisetemporalsublayeraccess
kind: property
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# hevcStepwiseTemporalSubLayerAccess

*Instance Property*

Indicates a step-wise temporal sublayer access (STSA) sample grouping.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var hevcStepwiseTemporalSubLayerAccess: Bool { get set }
```

## Discussion

Corresponds to ‘stsa’ sample group.

This attachment is read from and written to media files as specified in ISO/IEC 14496-15 section 8.4.7 Step-wise temporal layer access sample grouping.
