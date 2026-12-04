---
title: "init(value:timescale:flags:epoch:)"
path: /documentation/coremedia/cmtime/init(value:timescale:flags:epoch:)
url: https://developer.apple.com/documentation/coremedia/cmtime/init(value:timescale:flags:epoch:)
kind: init
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(value:timescale:flags:epoch:)

*Initializer*

Creates a time with a value, timescale, flags, and epoch.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(value: CMTimeValue, timescale: CMTimeScale, flags: CMTimeFlags, epoch: CMTimeEpoch)
```

## Parameters

- `value`: An integer time value.
- `timescale`: An integer timescale value.
- `flags`: Optional flags to specify for the time.
- `epoch`: An epoch for the time, which is typically `0`.

## See Also

### Creating a Time

- [`init(value:timescale:)`](init(value_timescale_)~83161c.md) — Creates a time with a value and timescale.
- [`init(seconds:preferredTimescale:)`](init(seconds_preferredtimescale_)~5e90dd.md) — Creates a time that represents number of seconds in a preferred timescale.
- [`init()`](init().md) — Creates a time with an invalid value.
