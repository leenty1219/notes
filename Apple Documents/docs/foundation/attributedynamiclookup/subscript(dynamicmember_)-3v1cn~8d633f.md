---
title: "subscript(dynamicMember:)"
path: /documentation/foundation/attributedynamiclookup/subscript(dynamicmember:)-3v1cn
url: https://developer.apple.com/documentation/foundation/attributedynamiclookup/subscript(dynamicmember:)-3v1cn
kind: subscript
module: Foundation
platforms: "macOS 12.0+"
---

# subscript(dynamicMember:)

*Instance Subscript*

Returns the attributed string key for a specified AppKit key path.

**Availability:** macOS 12.0+

```swift
subscript<T>(dynamicMember keyPath: KeyPath<AttributeScopes.AppKitAttributes, T>) -> T where T : AttributedStringKey { get }
```

## See Also

### Accessing Framework Attribute Scopes

- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-3nor6~51414b.md) — Returns the attributed string key for a specified Foundation key path.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-3neai~8acae7.md) — Returns the attributed string key for a specified Foundation number format key path.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-3q4ap~324aa2.md) — Returns the attributed string key for a specified SwiftUI key path.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-4yyyo~84af5d.md) — Returns the attributed string key for a specified UIKit key path.
