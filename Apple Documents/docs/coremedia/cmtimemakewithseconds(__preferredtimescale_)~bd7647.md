---
title: "CMTimeMakeWithSeconds(_:preferredTimescale:)"
path: /documentation/coremedia/cmtimemakewithseconds(_:preferredtimescale:)
url: https://developer.apple.com/documentation/coremedia/cmtimemakewithseconds(_:preferredtimescale:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeMakeWithSeconds(_:preferredTimescale:)

*Function*

Creates a time that represents a number of seconds in a preferred timescale.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeMakeWithSeconds(_ seconds: Float64, preferredTimescale: Int32) -> CMTime
```

## Parameters

- `seconds`: The number of seconds to represent.
- `preferredTimescale`: The preferred timescale of the time.

## Return Value

A time structure.

## Discussion

Specify a positive preferred timescale value, or the resulting time is [`invalid`](cmtime/invalid.md).

If you specify a value that causes an overflow, the system repeatedly halves the value until the overflow goes away or the timescale equals `1`. If the value still overflows at that point, the system sets the value to positive or negative infinity.

Query the [`hasBeenRounded`](cmtimeflags/hasbeenrounded.md) property value to determine whether the value, when converted back to seconds, precisely matches the original seconds value.

## See Also

### Creating a Time

- [`CMTimeMake(value:timescale:)`](cmtimemake(value_timescale_)~2175f3.md) — Creates a time with a value and timescale.
- [`CMTimeMakeWithEpoch(value:timescale:epoch:)`](cmtimemakewithepoch(value_timescale_epoch_)~9a9423.md) — Creates a time with a value, timescale, and epoch.
- [`CMTimeMakeFromDictionary(_:)`](cmtimemakefromdictionary(__)~b1f8fb.md) — Creates a time from a dictionary representation of its fields.
