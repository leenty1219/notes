---
title: "preferredIOBufferDuration"
path: /documentation/avfaudio/avaudiosession/preferrediobufferduration
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/preferrediobufferduration
kind: property
module: AVFAudio
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# preferredIOBufferDuration

*Instance Property*

The preferred I/O buffer duration, in seconds.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
var preferredIOBufferDuration: TimeInterval { get }
```

## Discussion

The value of this property indicates the buffer duration selected using the [`setPreferredIOBufferDuration(_:)`](setpreferrediobufferduration(__)~2ca6ac.md) method.

To determine the actual buffer duration, query the [`ioBufferDuration`](iobufferduration.md) property.

## See Also

### Configuring I/O buffer duration

- [`ioBufferDuration`](iobufferduration.md) — The current I/O buffer duration, in seconds.
- [`setPreferredIOBufferDuration(_:)`](setpreferrediobufferduration(__)~2ca6ac.md) — Sets the preferred audio I/O buffer duration.
