---
title: "setSet(_:)"
path: /documentation/foundation/nsmutableset/setset(_:)
url: https://developer.apple.com/documentation/foundation/nsmutableset/setset(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setSet(_:)

*Instance Method*

Empties the receiving set, then adds each object contained in another given set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setSet(_ otherSet: Set<AnyHashable>)
```

## Parameters

- `otherSet`: The set whose members replace the receiving set’s content.

## See Also

### Combining and recombining sets

- [`union(_:)`](union(__)~601923.md) — Adds each object in another given set to the receiving set, if not present.
- [`minus(_:)`](minus(__)~95cd3d.md) — Removes each object in another given set from the receiving set, if present.
- [`intersect(_:)`](intersect(__)~bd9aeb.md) — Removes from the receiving set each object that isn’t a member of another given set.
