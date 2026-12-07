---
title: "init(_:order:)"
path: /documentation/foundation/sortdescriptor/init(_:order:)-5y1wt
url: https://developer.apple.com/documentation/foundation/sortdescriptor/init(_:order:)-5y1wt
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(_:order:)

*Initializer*

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(_ keyPath: any KeyPath<Compared, Int64?> & Sendable, order: SortOrder = .forward) where Compared : NSObject
```
