---
title: "hostTime"
path: /documentation/avfaudio/avaudiotime/hosttime
url: https://developer.apple.com/documentation/avfaudio/avaudiotime/hosttime
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# hostTime

*Instance Property*

The host time.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var hostTime: UInt64 { get }
```

## See Also

### Manipulating host time

- [`isHostTimeValid`](ishosttimevalid.md) — A Boolean value that indicates whether the host time value is valid.
- [`hostTime(forSeconds:)`](hosttime(forseconds_)~b1be7c.md) — Converts seconds to host time.
- [`seconds(forHostTime:)`](seconds(forhosttime_)~0898b6.md) — Converts host time to seconds.
