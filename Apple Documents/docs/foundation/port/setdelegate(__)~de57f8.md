---
title: "setDelegate(_:)"
path: /documentation/foundation/port/setdelegate(_:)
url: https://developer.apple.com/documentation/foundation/port/setdelegate(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setDelegate(_:)

*Instance Method*

Sets the receiver’s delegate to a given object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setDelegate(_ anObject: (any PortDelegate)?)
```

## Parameters

- `anObject`: The delegate for the receiver.

## See Also

### Working with the delegate

- [`delegate()`](delegate().md) — Returns the receiver’s delegate.
