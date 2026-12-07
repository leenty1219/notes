---
title: "earlierDisplayTimesAllowed"
path: /documentation/coremedia/cmsamplebuffer/sampleattachments-swift.struct/earlierdisplaytimesallowed
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/sampleattachments-swift.struct/earlierdisplaytimesallowed
kind: property
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# earlierDisplayTimesAllowed

*Instance Property*

Indicates whether later samples may have earlier display times.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var earlierDisplayTimesAllowed: Bool? { get set }
```

## Discussion

This key has no default value. If this key is not present, this information for the sample is unknown.
