---
title: "rateAndAnchorTime(relativeTo:)"
path: /documentation/coremedia/cmsyncprotocol/rateandanchortime(relativeto:)
url: https://developer.apple.com/documentation/coremedia/cmsyncprotocol/rateandanchortime(relativeto:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# rateAndAnchorTime(relativeTo:)

*Instance Method*

Queries the relative rate of one timebase or clock relative to another timebase or clock, and the times of each timebase or clock at which the relative rate went into effect.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func rateAndAnchorTime<T>(relativeTo clockOrTimebase: T) throws -> (rate: Double, anchorTime: CMTime, referenceTime: CMTime) where T : CMSyncProtocol
```

## Parameters

- `clockOrTimebase`: The clock to compare to.

## See Also

### Getting the Time Rate

- [`rate(relativeTo:)`](rate(relativeto_)~0c4262.md) — Queries the relative rate of one timebase or clock relative to another timebase or clock.
