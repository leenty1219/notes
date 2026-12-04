---
title: "CMTimeMakeWithEpoch(value:timescale:epoch:)"
path: /documentation/coremedia/cmtimemakewithepoch(value:timescale:epoch:)
url: https://developer.apple.com/documentation/coremedia/cmtimemakewithepoch(value:timescale:epoch:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeMakeWithEpoch(value:timescale:epoch:)

*Function*

Creates a time with a value, timescale, and epoch.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeMakeWithEpoch(value: Int64, timescale: Int32, epoch: Int64) -> CMTime
```

## Parameters

- `value`: An integer time value.
- `timescale`: An integer timescale value.
- `epoch`: An integer epoch value.

## Return Value

A time structure.

## See Also

### Creating a Time

- [`CMTimeMake(value:timescale:)`](cmtimemake(value_timescale_)~2175f3.md) — Creates a time with a value and timescale.
- [`CMTimeMakeWithSeconds(_:preferredTimescale:)`](cmtimemakewithseconds(__preferredtimescale_)~bd7647.md) — Creates a time that represents a number of seconds in a preferred timescale.
- [`CMTimeMakeFromDictionary(_:)`](cmtimemakefromdictionary(__)~b1f8fb.md) — Creates a time from a dictionary representation of its fields.
