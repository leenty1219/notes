---
title: "insert(_:)"
path: /documentation/foundation/characterset/insert(_:)
url: https://developer.apple.com/documentation/foundation/characterset/insert(_:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# insert(_:)

*Instance Method*

Insert a `Unicode.Scalar` representation of a character into the `CharacterSet`.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@discardableResult mutating func insert(_ character: Unicode.Scalar) -> (inserted: Bool, memberAfterInsert: Unicode.Scalar)
```

## Discussion

`Unicode.Scalar` values are available on `Swift.String.UnicodeScalarView`.
