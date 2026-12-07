---
title: "itemTime(for:)"
path: /documentation/avfoundation/avplayeritemoutput/itemtime(for:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritemoutput/itemtime(for:)
kind: method
module: AVFoundation
platforms: "macOS 10.8+"
---

# itemTime(for:)

*Instance Method*

Converts a Core Video timestamp to the item’s timebase.

**Availability:** macOS 10.8+

```swift
func itemTime(for timestamp: CVTimeStamp) -> CMTime
```

## Parameters

- `timestamp`: A timestamp value provided by the Core Video framework.

## Return Value

The equivalent time in the item’s timebase.

## See Also

### Time conversion

- [`itemTime(forHostTime:)`](itemtime(forhosttime_)~cd99b2.md) — Converts a host time, specified in seconds, to the item’s timebase.
- [`itemTime(forMachAbsoluteTime:)`](itemtime(formachabsolutetime_)~a5521c.md) — Converts a Mach host time to the item’s timebase.
