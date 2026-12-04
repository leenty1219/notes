---
title: "property(forKey:)"
path: /documentation/foundation/stream/property(forkey:)
url: https://developer.apple.com/documentation/foundation/stream/property(forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# property(forKey:)

*Instance Method*

Returns the receiver’s property for a given key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func property(forKey key: Stream.PropertyKey) -> Any?
```

## Parameters

- `key`: The key for one of the receiver’s properties. See Constants for a description of the available property-key constants and associated values.

## Return Value

The receiver’s property for the key `key`.

## See Also

### Configuring Streams

- [`setProperty(_:forKey:)`](setproperty(__forkey_)~4df1aa.md) — Attempts to set the value of a given property of the receiver and returns a Boolean value that indicates whether the value is accepted by the receiver.
- [`delegate`](delegate.md) — Sets the receiver’s delegate.
