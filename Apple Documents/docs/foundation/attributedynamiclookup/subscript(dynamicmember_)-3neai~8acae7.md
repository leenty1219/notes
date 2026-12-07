---
title: "subscript(dynamicMember:)"
path: /documentation/foundation/attributedynamiclookup/subscript(dynamicmember:)-3neai
url: https://developer.apple.com/documentation/foundation/attributedynamiclookup/subscript(dynamicmember:)-3neai
kind: subscript
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# subscript(dynamicMember:)

*Instance Subscript*

Returns the attributed string key for a specified Foundation number format key path.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
subscript<T>(dynamicMember keyPath: KeyPath<AttributeScopes.FoundationAttributes.NumberFormatAttributes, T>) -> T where T : AttributedStringKey { get }
```

## See Also

### Accessing Framework Attribute Scopes

- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-3nor6~51414b.md) — Returns the attributed string key for a specified Foundation key path.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-3q4ap~324aa2.md) — Returns the attributed string key for a specified SwiftUI key path.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-4yyyo~84af5d.md) — Returns the attributed string key for a specified UIKit key path.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-3v1cn~8d633f.md) — Returns the attributed string key for a specified AppKit key path.
