---
title: "init(value:timescale:)"
path: /documentation/coremedia/cmtime/init(value:timescale:)
url: https://developer.apple.com/documentation/coremedia/cmtime/init(value:timescale:)
kind: init
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(value:timescale:)

*Initializer*

Creates a time with a value and timescale.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(value: CMTimeValue, timescale: CMTimeScale)
```

## Parameters

- `value`: An integer time value.
- `timescale`: An integer timescale value.

## See Also

### Creating a Time

- [`init(value:timescale:flags:epoch:)`](init(value_timescale_flags_epoch_)~e7cb4a.md) — Creates a time with a value, timescale, flags, and epoch.
- [`init(seconds:preferredTimescale:)`](init(seconds_preferredtimescale_)~5e90dd.md) — Creates a time that represents number of seconds in a preferred timescale.
- [`init()`](init().md) — Creates a time with an invalid value.
