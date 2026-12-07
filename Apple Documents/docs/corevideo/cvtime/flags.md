---
title: "flags"
path: /documentation/corevideo/cvtime/flags
url: https://developer.apple.com/documentation/corevideo/cvtime/flags
kind: property
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# flags

*Instance Property*

The flags associated with the `CVTime` value. See [CVTime Values](../cvtime-values.md) for possible values. If `kCVTimeIsIndefinite` is set, you should not use any of the other fields in this structure.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
var flags: Int32
```

## See Also

### Properties

- [`timeScale`](timescale.md) — The time scale for this value.
- [`timeValue`](timevalue.md) — The time value.
