---
title: "rate(relativeTo:)"
path: /documentation/coremedia/cmsyncprotocol/rate(relativeto:)
url: https://developer.apple.com/documentation/coremedia/cmsyncprotocol/rate(relativeto:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# rate(relativeTo:)

*Instance Method*

Queries the relative rate of one timebase or clock relative to another timebase or clock.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func rate<T>(relativeTo clockOrTimebase: T) -> Double where T : CMSyncProtocol
```

## Parameters

- `clockOrTimebase`: The clock to compare to.

## See Also

### Getting the Time Rate

- [`rateAndAnchorTime(relativeTo:)`](rateandanchortime(relativeto_)~685189.md) — Queries the relative rate of one timebase or clock relative to another timebase or clock, and the times of each timebase or clock at which the relative rate went into effect.
