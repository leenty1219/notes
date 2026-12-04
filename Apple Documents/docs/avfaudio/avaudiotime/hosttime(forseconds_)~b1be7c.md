---
title: "hostTime(forSeconds:)"
path: /documentation/avfaudio/avaudiotime/hosttime(forseconds:)
url: https://developer.apple.com/documentation/avfaudio/avaudiotime/hosttime(forseconds:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# hostTime(forSeconds:)

*Type Method*

Converts seconds to host time.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func hostTime(forSeconds seconds: TimeInterval) -> UInt64
```

## Parameters

- `seconds`: The number of seconds.

## Return Value

The host time that represents the seconds you specify.

## See Also

### Manipulating host time

- [`hostTime`](hosttime.md) — The host time.
- [`isHostTimeValid`](ishosttimevalid.md) — A Boolean value that indicates whether the host time value is valid.
- [`seconds(forHostTime:)`](seconds(forhosttime_)~0898b6.md) — Converts host time to seconds.
