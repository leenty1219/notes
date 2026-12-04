---
title: "append(contentsOf:)"
path: /documentation/foundation/data/append(contentsof:)-xeqk
url: https://developer.apple.com/documentation/foundation/data/append(contentsof:)-xeqk
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# append(contentsOf:)

*Instance Method*

Appends the bytes in the specified sequence to the end of the data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
mutating func append(contentsOf elements: some ContiguousBytes & Sequence<UInt8>)
```
