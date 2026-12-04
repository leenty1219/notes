---
title: "subscript(dynamicMember:)"
path: /documentation/foundation/attributedstring/runs-swift.struct/run/subscript(dynamicmember:)-66vfm
url: https://developer.apple.com/documentation/foundation/attributedstring/runs-swift.struct/run/subscript(dynamicmember:)-66vfm
kind: subscript
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# subscript(dynamicMember:)

*Instance Subscript*

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
subscript<S>(dynamicMember keyPath: KeyPath<AttributeScopes, S.Type>) -> ScopedAttributeContainer<S> where S : AttributeScope { get }
```
