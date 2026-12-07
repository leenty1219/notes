---
title: "delegate"
path: /documentation/coremotion/cmfalldetectionmanager/delegate
url: https://developer.apple.com/documentation/coremotion/cmfalldetectionmanager/delegate
kind: property
module: Core Motion
platforms: "watchOS 7.2+"
---

# delegate

*Instance Property*

A delegate that can receive notifications about fall detection events.

**Availability:** watchOS 7.2+

```swift
weak var delegate: (any CMFallDetectionDelegate)? { get set }
```

## See Also

### Handling Events

- [`CMFallDetectionDelegate`](../cmfalldetectiondelegate.md) — A delegate that receives information about fall detection events and authorization status changes.
