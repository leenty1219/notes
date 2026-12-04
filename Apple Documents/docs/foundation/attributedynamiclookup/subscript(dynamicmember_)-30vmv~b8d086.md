---
title: "subscript(dynamicMember:)"
path: /documentation/foundation/attributedynamiclookup/subscript(dynamicmember:)-30vmv
url: https://developer.apple.com/documentation/foundation/attributedynamiclookup/subscript(dynamicmember:)-30vmv
kind: subscript
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# subscript(dynamicMember:)

*Instance Subscript*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
subscript<T>(dynamicMember keyPath: KeyPath<AttributeScopes.FoundationAttributes.LocalizedStringArgumentAttributes, T>) -> T where T : AttributedStringKey { get }
```
