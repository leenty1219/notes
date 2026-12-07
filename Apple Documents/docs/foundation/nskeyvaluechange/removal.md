---
title: "NSKeyValueChange.removal"
path: /documentation/foundation/nskeyvaluechange/removal
url: https://developer.apple.com/documentation/foundation/nskeyvaluechange/removal
kind: case
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSKeyValueChange.removal

*Case*

Indicates that an object has been removed from the to-many relationship that is being observed.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case removal
```

## See Also

### Constants

- [`NSKeyValueChange.setting`](setting.md) — Indicates that the value of the observed key path was set to a new value. This change can occur when observing an attribute of an object, as well as properties that specify to-one and to-many relationships.
- [`NSKeyValueChange.insertion`](insertion.md) — Indicates that an object has been inserted into the to-many relationship that is being observed.
- [`NSKeyValueChange.replacement`](replacement.md) — Indicates that an object has been replaced in the to-many relationship that is being observed.
