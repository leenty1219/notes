---
title: "new"
path: /documentation/foundation/nskeyvalueobservingoptions/new
url: https://developer.apple.com/documentation/foundation/nskeyvalueobservingoptions/new
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# new

*Type Property*

Indicates that the change dictionary should provide the new attribute value, if applicable.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var new: NSKeyValueObservingOptions { get }
```

## See Also

### Constants

- [`old`](old.md) — Indicates that the change dictionary should contain the old attribute value, if applicable.
- [`initial`](initial.md) — If specified, a notification should be sent to the observer immediately, before the observer registration method even returns.
- [`prior`](prior.md) — Whether separate notifications should be sent to the observer before and after each change, instead of a single notification after the change.
