---
title: "timeScale"
path: /documentation/corevideo/cvtime/timescale
url: https://developer.apple.com/documentation/corevideo/cvtime/timescale
kind: property
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# timeScale

*Instance Property*

The time scale for this value.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
var timeScale: Int32
```

## See Also

### Properties

- [`flags`](flags.md) — The flags associated with the `CVTime` value. See [CVTime Values](../cvtime-values.md) for possible values. If `kCVTimeIsIndefinite` is set, you should not use any of the other fields in this structure.
- [`timeValue`](timevalue.md) — The time value.
