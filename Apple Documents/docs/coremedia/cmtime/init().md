---
title: "init()"
path: /documentation/coremedia/cmtime/init()
url: https://developer.apple.com/documentation/coremedia/cmtime/init()
kind: init
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# init()

*Initializer*

Creates a time with an invalid value.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
init()
```

## Discussion

Using this initializer creates a time equal to [`invalid`](invalid.md).

## See Also

### Creating a Time

- [`init(value:timescale:)`](init(value_timescale_)~83161c.md) — Creates a time with a value and timescale.
- [`init(value:timescale:flags:epoch:)`](init(value_timescale_flags_epoch_)~e7cb4a.md) — Creates a time with a value, timescale, flags, and epoch.
- [`init(seconds:preferredTimescale:)`](init(seconds_preferredtimescale_)~5e90dd.md) — Creates a time that represents number of seconds in a preferred timescale.
