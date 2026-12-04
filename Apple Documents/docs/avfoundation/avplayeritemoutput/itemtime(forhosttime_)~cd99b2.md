---
title: "itemTime(forHostTime:)"
path: /documentation/avfoundation/avplayeritemoutput/itemtime(forhosttime:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritemoutput/itemtime(forhosttime:)
kind: method
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# itemTime(forHostTime:)

*Instance Method*

Converts a host time, specified in seconds, to the item’s timebase.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func itemTime(forHostTime hostTimeInSeconds: CFTimeInterval) -> CMTime
```

## Parameters

- `hostTimeInSeconds`: A host time value, specified in seconds. For example, you might specify the time value returned by the [`CACurrentMediaTime()`](../../quartzcore/cacurrentmediatime().md) function or the timestamp from a [`CADisplayLink`](../../quartzcore/cadisplaylink.md) object for this parameter.

## Return Value

The equivalent time in the item’s timebase.

## Discussion

The timestamp associated with a [`CADisplayLink`](../../quartzcore/cadisplaylink.md) object represents the time of the most recent screen refresh, which is usually a time in the past. If you want to find the time associated with the next screen refresh, you need to increment the timestamp by the value in the display link’s `duration` property.

## See Also

### Time conversion

- [`itemTime(forMachAbsoluteTime:)`](itemtime(formachabsolutetime_)~a5521c.md) — Converts a Mach host time to the item’s timebase.
- [`itemTime(for:)`](itemtime(for_)~f323f2.md) — Converts a Core Video timestamp to the item’s timebase.
