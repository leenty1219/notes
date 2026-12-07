---
title: "time(withTimescale:rounding:)"
path: /documentation/coremedia/cmtimebase/time(withtimescale:rounding:)
url: https://developer.apple.com/documentation/coremedia/cmtimebase/time(withtimescale:rounding:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# time(withTimescale:rounding:)

*Instance Method*

Returns the current time in the timescale you request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func time(withTimescale timescale: CMTimeScale, rounding: CMTimeRoundingMethod = .`default`) -> CMTime
```

## See Also

### Getting and Setting Time

- [`setTime(_:)`](settime(__)~c1ecc1.md) — Sets the current time.
