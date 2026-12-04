---
title: "subframes"
path: /documentation/corevideo/cvsmptetime/subframes
url: https://developer.apple.com/documentation/corevideo/cvsmptetime/subframes
kind: property
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# subframes

*Instance Property*

The number of subframes in the full message.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
var subframes: Int16
```

## See Also

### Properties

- [`counter`](counter.md) — The total number of messages received.
- [`flags`](flags.md) — A set of flags that indicate the SMPTE state.
- [`frames`](frames.md) — The number of frames in the full message.
- [`hours`](hours.md) — The number of hours in the full message.
- [`minutes`](minutes.md) — The number of minutes in the full message.
- [`seconds`](seconds.md) — The number of seconds in the full message.
- [`subframeDivisor`](subframedivisor.md) — The number of subframes per frame (typically, 80).
- [`type`](type.md) — The kind of SMPTE time type.
