---
title: "epoch"
path: /documentation/coremedia/cmtime/epoch
url: https://developer.apple.com/documentation/coremedia/cmtime/epoch
kind: property
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# epoch

*Instance Property*

The epoch of the time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
var epoch: CMTimeEpoch
```

## Discussion

Use the epoch to differentiate between equal timestamps that are different due to looping, multi-item sequencing, and so on.

## See Also

### Accessing Time Values

- [`value`](value.md) — A time value that represents the numerator of a rational time.
- [`timescale`](timescale.md) — A timescale that represents the denominator of a rational time.
- [`flags`](flags.md) — The flags associated with a time.
