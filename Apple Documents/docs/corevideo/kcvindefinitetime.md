---
title: "kCVIndefiniteTime"
path: /documentation/corevideo/kcvindefinitetime
url: https://developer.apple.com/documentation/corevideo/kcvindefinitetime
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# kCVIndefiniteTime

*Global Variable*

An unknown or indefinite time. For example, [`CVDisplayLinkGetNominalOutputVideoRefreshPeriod(_:)`](cvdisplaylinkgetnominaloutputvideorefreshperiod(__)~916219.md) returns `kCVIndefiniteTime` if the display link specified is not valid.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
let kCVIndefiniteTime: CVTime
```

## See Also

### Constants

- [`kCVZeroTime`](kcvzerotime.md) — Zero time or duration. For example, [`CVDisplayLinkGetOutputVideoLatency(_:)`](cvdisplaylinkgetoutputvideolatency(__)~d333ff.md) returns `kCVZeroTime` for zero video latency.
