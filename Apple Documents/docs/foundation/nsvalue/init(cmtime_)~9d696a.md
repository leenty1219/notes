---
title: "init(CMTime:)"
path: /documentation/foundation/nsvalue/init(cmtime:)
url: https://developer.apple.com/documentation/foundation/nsvalue/init(cmtime:)
kind: init
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# init(CMTime:)

*Initializer*

Creates a new value object containing the specified CoreMedia time structure.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
init(CMTime time: CMTime)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
init(time: CMTime)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `time`: The value for the new object.

## Return Value

A new value object that contains the media time information.

## See Also

### Related Documentation

- [`CMTime`](../../coremedia/cmtime.md) — A structure that represents time.

### Working with Media Time Values

- [`init(CMTimeRange:)`](init(cmtimerange_)~33b101.md) — Creates a new value object containing the specified CoreMedia time range structure.
- [`init(CMTimeMapping:)`](init(cmtimemapping_)~9aeb73.md) — Creates a new value object containing the specified CoreMedia time mapping structure.
- [`timeValue`](timevalue.md) — The CoreMedia time structure representation of the value.
- [`timeRangeValue`](timerangevalue.md) — The CoreMedia time range structure representation of the value.
- [`timeMappingValue`](timemappingvalue.md) — The CoreMedia time mapping structure representation of the value.
