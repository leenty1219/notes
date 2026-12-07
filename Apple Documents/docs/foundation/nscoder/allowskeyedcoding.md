---
title: "allowsKeyedCoding"
path: /documentation/foundation/nscoder/allowskeyedcoding
url: https://developer.apple.com/documentation/foundation/nscoder/allowskeyedcoding
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# allowsKeyedCoding

*Instance Property*

A Boolean value that indicates whether the receiver supports keyed coding of objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var allowsKeyedCoding: Bool { get }
```

## Discussion

[`false`](../../swift/false.md) by default. Concrete subclasses that support keyed coding, such as `NSKeyedArchiver`, need to override this property to return [`true`](../../swift/true.md).

## See Also

### Related Documentation

- [Archives and Serializations Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Archiving/Archiving.html#//apple_ref/doc/uid/10000047i)

### Inspecting a Coder

- [`containsValue(forKey:)`](containsvalue(forkey_)~c7b4d3.md) — Returns a Boolean value that indicates whether an encoded value is available for a string.
- [`decodingFailurePolicy`](decodingfailurepolicy-swift.property.md) — The action the coder should take when decoding fails.
- [`NSCoder.DecodingFailurePolicy`](decodingfailurepolicy-swift.enum.md) — Policies describing the action the coder should take when encountering decode failures.
