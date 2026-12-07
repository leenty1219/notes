---
title: "isHostTimeValid"
path: /documentation/avfaudio/avaudiotime/ishosttimevalid
url: https://developer.apple.com/documentation/avfaudio/avaudiotime/ishosttimevalid
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isHostTimeValid

*Instance Property*

A Boolean value that indicates whether the host time value is valid.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isHostTimeValid: Bool { get }
```

## Discussion

This property returns [`true`](../../swift/true.md) if the [`hostTime`](hosttime.md) property is valid; otherwise, it returns [`false`](../../swift/false.md).

## See Also

### Manipulating host time

- [`hostTime`](hosttime.md) — The host time.
- [`hostTime(forSeconds:)`](hosttime(forseconds_)~b1be7c.md) — Converts seconds to host time.
- [`seconds(forHostTime:)`](seconds(forhosttime_)~0898b6.md) — Converts host time to seconds.
