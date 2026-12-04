---
title: "init(CMTimeRange:)"
path: /documentation/foundation/nsvalue/init(cmtimerange:)
url: https://developer.apple.com/documentation/foundation/nsvalue/init(cmtimerange:)
kind: init
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# init(CMTimeRange:)

*Initializer*

Creates a new value object containing the specified CoreMedia time range structure.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
init(CMTimeRange timeRange: CMTimeRange)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
init(timeRange: CMTimeRange)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `timeRange`: The value for the new object.

## Return Value

A new value object that contains the time range information.

## See Also

### Related Documentation

- [`CMTimeRange`](../../coremedia/cmtimerange.md) — A structure that represents a time range.

### Working with Media Time Values

- [`init(CMTime:)`](init(cmtime_)~9d696a.md) — Creates a new value object containing the specified CoreMedia time structure.
- [`init(CMTimeMapping:)`](init(cmtimemapping_)~9aeb73.md) — Creates a new value object containing the specified CoreMedia time mapping structure.
- [`timeValue`](timevalue.md) — The CoreMedia time structure representation of the value.
- [`timeRangeValue`](timerangevalue.md) — The CoreMedia time range structure representation of the value.
- [`timeMappingValue`](timemappingvalue.md) — The CoreMedia time mapping structure representation of the value.
