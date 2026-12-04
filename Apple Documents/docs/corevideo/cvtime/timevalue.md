---
title: "timeValue"
path: /documentation/corevideo/cvtime/timevalue
url: https://developer.apple.com/documentation/corevideo/cvtime/timevalue
kind: property
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# timeValue

*Instance Property*

The time value.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
var timeValue: Int64
```

## See Also

### Properties

- [`flags`](flags.md) — The flags associated with the `CVTime` value. See [CVTime Values](../cvtime-values.md) for possible values. If `kCVTimeIsIndefinite` is set, you should not use any of the other fields in this structure.
- [`timeScale`](timescale.md) — The time scale for this value.
