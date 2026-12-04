---
title: "update(with:)"
path: /documentation/foundation/characterset/update(with:)
url: https://developer.apple.com/documentation/foundation/characterset/update(with:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# update(with:)

*Instance Method*

Insert a `Unicode.Scalar` representation of a character into the `CharacterSet`.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@discardableResult mutating func update(with character: Unicode.Scalar) -> Unicode.Scalar?
```

## Discussion

`Unicode.Scalar` values are available on `Swift.String.UnicodeScalarView`.
