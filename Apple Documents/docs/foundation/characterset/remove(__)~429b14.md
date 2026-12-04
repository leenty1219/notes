---
title: "remove(_:)"
path: /documentation/foundation/characterset/remove(_:)
url: https://developer.apple.com/documentation/foundation/characterset/remove(_:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# remove(_:)

*Instance Method*

Remove a `Unicode.Scalar` representation of a character from the `CharacterSet`.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@discardableResult mutating func remove(_ character: Unicode.Scalar) -> Unicode.Scalar?
```

## Discussion

`Unicode.Scalar` values are available on `Swift.String.UnicodeScalarView`.
