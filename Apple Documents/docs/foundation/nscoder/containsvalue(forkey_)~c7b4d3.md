---
title: "containsValue(forKey:)"
path: /documentation/foundation/nscoder/containsvalue(forkey:)
url: https://developer.apple.com/documentation/foundation/nscoder/containsvalue(forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# containsValue(forKey:)

*Instance Method*

Returns a Boolean value that indicates whether an encoded value is available for a string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func containsValue(forKey key: String) -> Bool
```

## Discussion

Subclasses must override this method if they perform keyed coding.

The string is passed as `key`.

## See Also

### Inspecting a Coder

- [`allowsKeyedCoding`](allowskeyedcoding.md) — A Boolean value that indicates whether the receiver supports keyed coding of objects.
- [`decodingFailurePolicy`](decodingfailurepolicy-swift.property.md) — The action the coder should take when decoding fails.
- [`NSCoder.DecodingFailurePolicy`](decodingfailurepolicy-swift.enum.md) — Policies describing the action the coder should take when encountering decode failures.
