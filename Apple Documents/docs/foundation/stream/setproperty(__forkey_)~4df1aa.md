---
title: "setProperty(_:forKey:)"
path: /documentation/foundation/stream/setproperty(_:forkey:)
url: https://developer.apple.com/documentation/foundation/stream/setproperty(_:forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setProperty(_:forKey:)

*Instance Method*

Attempts to set the value of a given property of the receiver and returns a Boolean value that indicates whether the value is accepted by the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setProperty(_ property: Any?, forKey key: Stream.PropertyKey) -> Bool
```

## Parameters

- `property`: The value for `key`.
- `key`: The key for one of the receiver’s properties. See Constants for a description of the available property-key constants and expected values.

## Return Value

[`true`](../../swift/true.md) if the value is accepted by the receiver, otherwise [`false`](../../swift/false.md).

## See Also

### Configuring Streams

- [`property(forKey:)`](property(forkey_)~a50f73.md) — Returns the receiver’s property for a given key.
- [`delegate`](delegate.md) — Sets the receiver’s delegate.
