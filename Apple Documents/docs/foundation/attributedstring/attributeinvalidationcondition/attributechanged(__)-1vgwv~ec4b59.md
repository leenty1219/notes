---
title: "attributeChanged(_:)"
path: /documentation/foundation/attributedstring/attributeinvalidationcondition/attributechanged(_:)-1vgwv
url: https://developer.apple.com/documentation/foundation/attributedstring/attributeinvalidationcondition/attributechanged(_:)-1vgwv
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# attributeChanged(_:)

*Type Method*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func attributeChanged<T>(_ key: KeyPath<AttributeDynamicLookup, T>) -> AttributedString.AttributeInvalidationCondition where T : AttributedStringKey
```
