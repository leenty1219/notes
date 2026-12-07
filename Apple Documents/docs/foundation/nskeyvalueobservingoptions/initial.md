---
title: "initial"
path: /documentation/foundation/nskeyvalueobservingoptions/initial
url: https://developer.apple.com/documentation/foundation/nskeyvalueobservingoptions/initial
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# initial

*Type Property*

If specified, a notification should be sent to the observer immediately, before the observer registration method even returns.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var initial: NSKeyValueObservingOptions { get }
```

## Discussion

The change dictionary in the notification will always contain an [`newKey`](../nskeyvaluechangekey/newkey.md) entry if [`new`](new.md) is also specified but will never contain an [`oldKey`](../nskeyvaluechangekey/oldkey.md) entry. (In an initial notification the current value of the observed property may be old, but it’s new to the observer.) You can use this option instead of explicitly invoking, at the same time, code that is also invoked by the observer’s [`observeValue(forKeyPath:of:change:context:)`](../../objectivec/nsobject-swift.class/observevalue(forkeypath_of_change_context_)~7195e1.md) method. When this option is used with[`addObserver(_:forKeyPath:options:context:)`](../../objectivec/nsobject-swift.class/addobserver(__forkeypath_options_context_)~f8b213.md) a notification will be sent for each indexed object to which the observer is being added.

## See Also

### Constants

- [`new`](new.md) — Indicates that the change dictionary should provide the new attribute value, if applicable.
- [`old`](old.md) — Indicates that the change dictionary should contain the old attribute value, if applicable.
- [`prior`](prior.md) — Whether separate notifications should be sent to the observer before and after each change, instead of a single notification after the change.
