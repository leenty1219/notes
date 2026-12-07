---
title: "mutableCopy(with:)"
path: /documentation/avfoundation/avcaptionregion/mutablecopy(with:)
url: https://developer.apple.com/documentation/avfoundation/avcaptionregion/mutablecopy(with:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# mutableCopy(with:)

*Instance Method*

Creates a mutable copy of a caption region.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
func mutableCopy(with zone: NSZone? = nil) -> Any
```

## Parameters

- `zone`: The system ignores this parameter. Objective-C doesn’t no longer supports memory zones.

## Return Value

A copy of the region.

## Discussion

This method throws an exception if the caption region contains an identifier.

## See Also

### Processing regions

- [`encode(with:)`](encode(with_)~108736.md) — Encodes the region using the specified encoder.
- [`isEqual(_:)`](isequal(__)~bb77a6.md) — Returns a Boolean value that indicates whether an object equals another.
