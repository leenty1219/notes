---
title: "CMTimeMake(value:timescale:)"
path: /documentation/coremedia/cmtimemake(value:timescale:)
url: https://developer.apple.com/documentation/coremedia/cmtimemake(value:timescale:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeMake(value:timescale:)

*Function*

Creates a time with a value and timescale.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeMake(value: Int64, timescale: Int32) -> CMTime
```

## Parameters

- `value`: An integer time value.
- `timescale`: An integer timescale.

## Return Value

A time structure.

## See Also

### Creating a Time

- [`CMTimeMakeWithEpoch(value:timescale:epoch:)`](cmtimemakewithepoch(value_timescale_epoch_)~9a9423.md) — Creates a time with a value, timescale, and epoch.
- [`CMTimeMakeWithSeconds(_:preferredTimescale:)`](cmtimemakewithseconds(__preferredtimescale_)~bd7647.md) — Creates a time that represents a number of seconds in a preferred timescale.
- [`CMTimeMakeFromDictionary(_:)`](cmtimemakefromdictionary(__)~b1f8fb.md) — Creates a time from a dictionary representation of its fields.
