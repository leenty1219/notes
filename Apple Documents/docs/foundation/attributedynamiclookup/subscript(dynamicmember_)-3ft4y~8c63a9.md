---
title: "subscript(dynamicMember:)"
path: /documentation/foundation/attributedynamiclookup/subscript(dynamicmember:)-3ft4y
url: https://developer.apple.com/documentation/foundation/attributedynamiclookup/subscript(dynamicmember:)-3ft4y
kind: subscript
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# subscript(dynamicMember:)

*Instance Subscript*

**Availability:** iOS 26.0+, iPadOS 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
subscript<T>(dynamicMember keyPath: KeyPath<AttributeScopes.SpeechAttributes, T>) -> T where T : AttributedStringKey { get }
```
