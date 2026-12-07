---
title: "presentationTimeStamp"
path: /documentation/coremedia/cmsampletiminginfo/presentationtimestamp
url: https://developer.apple.com/documentation/coremedia/cmsampletiminginfo/presentationtimestamp
kind: property
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# presentationTimeStamp

*Instance Property*

The time at which the sample will be presented.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
var presentationTimeStamp: CMTime
```

## Discussion

If a single struct applies to each of the samples, they all have this duration.

## See Also

### Properties

- [`decodeTimeStamp`](decodetimestamp.md) — The time at which the sample will be decoded.
- [`duration`](duration.md) — The duration of the sample.
