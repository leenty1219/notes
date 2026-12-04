---
title: "remove(from:forMode:)"
path: /documentation/foundation/port/remove(from:formode:)
url: https://developer.apple.com/documentation/foundation/port/remove(from:formode:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# remove(from:forMode:)

*Instance Method*

This method should be implemented by a subclass to stop monitoring of a port when removed from a give run loop in a given input mode.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func remove(from runLoop: RunLoop, forMode mode: RunLoop.Mode)
```

## Parameters

- `runLoop`: The run loop from which to remove the receiver.
- `mode`: The run loop mode from which to remove the receiver

## Discussion

This method should not be called directly.

## See Also

### Port monitoring

- [`schedule(in:forMode:)`](schedule(in_formode_)~49b145.md) — This method should be implemented by a subclass to set up monitoring of a port when added to a given run loop in a given input mode.
