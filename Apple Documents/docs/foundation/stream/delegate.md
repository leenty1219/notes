---
title: "delegate"
path: /documentation/foundation/stream/delegate
url: https://developer.apple.com/documentation/foundation/stream/delegate
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# delegate

*Instance Property*

Sets the receiver’s delegate.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
unowned(unsafe) var delegate: (any StreamDelegate)? { get set }
```

## Parameters

- `delegate`: The delegate for the receiver.

## Discussion

By default, a stream is its own delegate, and subclasses of `NSInputStream` and `NSOutputStream` must maintain this contract. If you override this method in a subclass, passing `nil` must restore the receiver as its own delegate. Delegates are not retained.

To learn about delegates and delegation, read “Delegation” in Cocoa Fundamentals Guide.

## See Also

### Configuring Streams

- [`property(forKey:)`](property(forkey_)~a50f73.md) — Returns the receiver’s property for a given key.
- [`setProperty(_:forKey:)`](setproperty(__forkey_)~4df1aa.md) — Attempts to set the value of a given property of the receiver and returns a Boolean value that indicates whether the value is accepted by the receiver.
