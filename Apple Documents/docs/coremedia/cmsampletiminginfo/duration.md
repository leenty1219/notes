---
title: "duration"
path: /documentation/coremedia/cmsampletiminginfo/duration
url: https://developer.apple.com/documentation/coremedia/cmsampletiminginfo/duration
kind: property
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# duration

*Instance Property*

The duration of the sample.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
var duration: CMTime
```

## Discussion

If a single struct applies to each of the samples, they all have this duration.

## See Also

### Properties

- [`decodeTimeStamp`](decodetimestamp.md) — The time at which the sample will be decoded.
- [`presentationTimeStamp`](presentationtimestamp.md) — The time at which the sample will be presented.
