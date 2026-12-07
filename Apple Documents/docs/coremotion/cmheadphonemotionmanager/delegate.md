---
title: "delegate"
path: /documentation/coremotion/cmheadphonemotionmanager/delegate
url: https://developer.apple.com/documentation/coremotion/cmheadphonemotionmanager/delegate
kind: property
module: Core Motion
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 14.0+, watchOS 7.0+"
---

# delegate

*Instance Property*

The object that receives headphone motion manager events.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 14.0+, watchOS 7.0+

```swift
weak var delegate: (any CMHeadphoneMotionManagerDelegate)? { get set }
```

## See Also

### Getting the Delegate

- [`CMHeadphoneMotionManagerDelegate`](../cmheadphonemotionmanagerdelegate.md) — A set of methods that defines an interface for connecting and disconnecting headphones.
