---
title: "isEqual(to:)"
path: /documentation/foundation/host/isequal(to:)
url: https://developer.apple.com/documentation/foundation/host/isequal(to:)
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 27.2)"
---

# isEqual(to:)

*Instance Method*

Indicates whether the receiver represents the same host as another `NSHost` object.

**Availability:** macOS 10.0+ (deprecated 27.2)

```swift
func isEqual(to aHost: Host) -> Bool
```

## Parameters

- `aHost`: Host to compare the receiver to.

## Return Value

[`true`](../../swift/true.md) when the receiver and `host` share at least one network address; [`false`](../../swift/false.md) otherwise.

## See Also

### Related Documentation

- [`addresses`](addresses.md) — Returns all the network addresses of the receiver. *(deprecated)*
