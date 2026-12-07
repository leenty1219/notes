---
title: "init(CMTimeMapping:)"
path: /documentation/foundation/nsvalue/init(cmtimemapping:)
url: https://developer.apple.com/documentation/foundation/nsvalue/init(cmtimemapping:)
kind: init
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# init(CMTimeMapping:)

*Initializer*

Creates a new value object containing the specified CoreMedia time mapping structure.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
init(CMTimeMapping timeMapping: CMTimeMapping)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
init(timeMapping: CMTimeMapping)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `timeMapping`: The value for the new object.

## Return Value

A new value object that contains the time mapping information.

## See Also

### Related Documentation

- [`CMTimeMapping`](../../coremedia/cmtimemapping.md) — A structure that maps a segment of a source time range to a target time range.

### Working with Media Time Values

- [`init(CMTime:)`](init(cmtime_)~9d696a.md) — Creates a new value object containing the specified CoreMedia time structure.
- [`init(CMTimeRange:)`](init(cmtimerange_)~33b101.md) — Creates a new value object containing the specified CoreMedia time range structure.
- [`timeValue`](timevalue.md) — The CoreMedia time structure representation of the value.
- [`timeRangeValue`](timerangevalue.md) — The CoreMedia time range structure representation of the value.
- [`timeMappingValue`](timemappingvalue.md) — The CoreMedia time mapping structure representation of the value.
