---
title: "durationOffset"
path: /documentation/avfoundation/avcaptionconversiontimerangeadjustment/durationoffset
url: https://developer.apple.com/documentation/avfoundation/avcaptionconversiontimerangeadjustment/durationoffset
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# durationOffset

*Instance Property*

The time value by which the system offsets the durations of captions to correct a problem.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
var durationOffset: CMTime { get }
```

## Discussion

The value may any numeric value, positive, negative, or zero.

## See Also

### Accessing time offsets

- [`startTimeOffset`](starttimeoffset.md) — The time value by which the system offsets the start times of captions to correct a problem.
