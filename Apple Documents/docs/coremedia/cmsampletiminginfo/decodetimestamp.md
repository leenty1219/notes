---
title: "decodeTimeStamp"
path: /documentation/coremedia/cmsampletiminginfo/decodetimestamp
url: https://developer.apple.com/documentation/coremedia/cmsampletiminginfo/decodetimestamp
kind: property
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# decodeTimeStamp

*Instance Property*

The time at which the sample will be decoded.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
var decodeTimeStamp: CMTime
```

## Discussion

If the samples are in presentation order, this must be set to `kCMTimeInvalid`.

## See Also

### Properties

- [`duration`](duration.md) — The duration of the sample.
- [`presentationTimeStamp`](presentationtimestamp.md) — The time at which the sample will be presented.
