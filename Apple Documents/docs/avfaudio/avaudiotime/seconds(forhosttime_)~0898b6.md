---
title: "seconds(forHostTime:)"
path: /documentation/avfaudio/avaudiotime/seconds(forhosttime:)
url: https://developer.apple.com/documentation/avfaudio/avaudiotime/seconds(forhosttime:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# seconds(forHostTime:)

*Type Method*

Converts host time to seconds.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func seconds(forHostTime hostTime: UInt64) -> TimeInterval
```

## Parameters

- `hostTime`: The host time.

## Return Value

The number of seconds that represent the host time you specify.

## See Also

### Manipulating host time

- [`hostTime`](hosttime.md) — The host time.
- [`isHostTimeValid`](ishosttimevalid.md) — A Boolean value that indicates whether the host time value is valid.
- [`hostTime(forSeconds:)`](hosttime(forseconds_)~b1be7c.md) — Converts seconds to host time.
