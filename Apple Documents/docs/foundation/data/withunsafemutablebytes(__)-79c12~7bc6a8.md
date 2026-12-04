---
title: "withUnsafeMutableBytes(_:)"
path: /documentation/foundation/data/withunsafemutablebytes(_:)-79c12
url: https://developer.apple.com/documentation/foundation/data/withunsafemutablebytes(_:)-79c12
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# withUnsafeMutableBytes(_:)

*Instance Method*

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
mutating func withUnsafeMutableBytes<E, ResultType>(_ body: (UnsafeMutableRawBufferPointer) throws(E) -> ResultType) throws(E) -> ResultType where E : Error, ResultType : ~Copyable
```
