---
title: "init(_:comparator:)"
path: /documentation/foundation/sortdescriptor/init(_:comparator:)-7vg3x
url: https://developer.apple.com/documentation/foundation/sortdescriptor/init(_:comparator:)-7vg3x
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(_:comparator:)

*Initializer*

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(_ keyPath: any KeyPath<Compared, String> & Sendable, comparator: String.StandardComparator = .localizedStandard) where Compared : NSObject
```
