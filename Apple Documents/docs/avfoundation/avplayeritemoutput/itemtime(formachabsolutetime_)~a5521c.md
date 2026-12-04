---
title: "itemTime(forMachAbsoluteTime:)"
path: /documentation/avfoundation/avplayeritemoutput/itemtime(formachabsolutetime:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritemoutput/itemtime(formachabsolutetime:)
kind: method
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# itemTime(forMachAbsoluteTime:)

*Instance Method*

Converts a Mach host time to the item’s timebase.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func itemTime(forMachAbsoluteTime machAbsoluteTime: Int64) -> CMTime
```

## Parameters

- `machAbsoluteTime`: The Mach host time to convert. You typically retrieve this value using the `mach_absolute_time` function.

## Return Value

The equivalent time in the item’s timebase.

## See Also

### Time conversion

- [`itemTime(forHostTime:)`](itemtime(forhosttime_)~cd99b2.md) — Converts a host time, specified in seconds, to the item’s timebase.
- [`itemTime(for:)`](itemtime(for_)~f323f2.md) — Converts a Core Video timestamp to the item’s timebase.
