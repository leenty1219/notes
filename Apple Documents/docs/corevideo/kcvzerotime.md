---
title: "kCVZeroTime"
path: /documentation/corevideo/kcvzerotime
url: https://developer.apple.com/documentation/corevideo/kcvzerotime
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# kCVZeroTime

*Global Variable*

Zero time or duration. For example, [`CVDisplayLinkGetOutputVideoLatency(_:)`](cvdisplaylinkgetoutputvideolatency(__)~d333ff.md) returns `kCVZeroTime` for zero video latency.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
let kCVZeroTime: CVTime
```

## See Also

### Constants

- [`kCVIndefiniteTime`](kcvindefinitetime.md) — An unknown or indefinite time. For example, [`CVDisplayLinkGetNominalOutputVideoRefreshPeriod(_:)`](cvdisplaylinkgetnominaloutputvideorefreshperiod(__)~916219.md) returns `kCVIndefiniteTime` if the display link specified is not valid.
