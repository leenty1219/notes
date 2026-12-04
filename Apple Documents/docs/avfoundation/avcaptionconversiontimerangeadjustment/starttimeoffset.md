---
title: "startTimeOffset"
path: /documentation/avfoundation/avcaptionconversiontimerangeadjustment/starttimeoffset
url: https://developer.apple.com/documentation/avfoundation/avcaptionconversiontimerangeadjustment/starttimeoffset
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# startTimeOffset

*Instance Property*

The time value by which the system offsets the start times of captions to correct a problem.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
var startTimeOffset: CMTime { get }
```

## Discussion

The value may any numeric value, positive, negative, or zero.

## See Also

### Accessing time offsets

- [`durationOffset`](durationoffset.md) — The time value by which the system offsets the durations of captions to correct a problem.
