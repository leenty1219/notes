---
title: "schedule(in:forMode:)"
path: /documentation/foundation/port/schedule(in:formode:)
url: https://developer.apple.com/documentation/foundation/port/schedule(in:formode:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# schedule(in:forMode:)

*Instance Method*

This method should be implemented by a subclass to set up monitoring of a port when added to a given run loop in a given input mode.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func schedule(in runLoop: RunLoop, forMode mode: RunLoop.Mode)
```

## Parameters

- `runLoop`: The run loop to which to add the receiver.
- `mode`: The run loop mode to which to add the receiver

## Discussion

This method should not be called directly.

## See Also

### Port monitoring

- [`remove(from:forMode:)`](remove(from_formode_)~0223a3.md) — This method should be implemented by a subclass to stop monitoring of a port when removed from a give run loop in a given input mode.
