---
title: "insert(charactersIn:)"
path: /documentation/foundation/characterset/insert(charactersin:)-7urdg
url: https://developer.apple.com/documentation/foundation/characterset/insert(charactersin:)-7urdg
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# insert(charactersIn:)

*Instance Method*

Insert a range of integer values in the `CharacterSet`.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
mutating func insert(charactersIn range: Range<Unicode.Scalar>)
```

## Discussion

It is the caller’s responsibility to ensure that the values represent valid `Unicode.Scalar` values, if that is what is desired.
